//! Servidor SMTP mínimo para desenvolvimento.
//!
//! Aceita qualquer remetente, destinatário e credencial, e entrega cada mensagem
//! num canal. Não existe código de envio: nada é reencaminhado para o exterior.

use std::{io, time::Duration};

use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::mpsc::UnboundedSender,
    time::timeout,
};

use crate::limites::{INATIVIDADE_SMTP, LINHA_DE_COMANDO_MAXIMA, TAMANHO_MAXIMO_MENSAGEM};

/// Mensagem tal como chegou, com o envelope SMTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recebida {
    pub remetente: String,
    pub destinatarios: Vec<String>,
    pub dados: Vec<u8>,
}

/// Aceita ligações até o recetor do canal ser fechado.
pub async fn servir(listener: TcpListener, canal: UnboundedSender<Recebida>) {
    loop {
        tokio::select! {
            () = canal.closed() => return,
            ligacao = listener.accept() => match ligacao {
                Ok((stream, _)) => {
                    let canal = canal.clone();
                    tokio::spawn(async move {
                        // Um erro aqui é só um cliente que se desligou.
                        let _ = atender(stream, canal).await;
                    });
                }
                // Por exemplo, falta de descritores: espera em vez de girar em vazio.
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
    }
}

async fn atender(mut stream: TcpStream, canal: UnboundedSender<Recebida>) -> io::Result<()> {
    let (leitura, escrita) = stream.split();
    sessao(BufReader::new(leitura), escrita, canal).await
}

async fn sessao<R, W>(
    mut leitor: R,
    mut saida: W,
    canal: UnboundedSender<Recebida>,
) -> io::Result<()>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut remetente: Option<String> = None;
    let mut destinatarios: Vec<String> = Vec::new();

    responder(&mut saida, "220 localhost Inboxide ESMTP").await?;

    loop {
        let linha = match ler_linha(&mut leitor, LINHA_DE_COMANDO_MAXIMA).await? {
            Linha::Fim => return Ok(()),
            Linha::Longa => {
                responder(&mut saida, "500 5.5.2 Linha demasiado longa").await?;
                continue;
            }
            Linha::Completa(bytes) => String::from_utf8_lossy(&bytes).trim().to_owned(),
        };
        let (verbo, argumento) = linha.split_once(' ').unwrap_or((&linha, ""));

        match verbo.to_ascii_uppercase().as_str() {
            "EHLO" => {
                remetente = None;
                destinatarios.clear();
                let resposta = format!(
                    "250-localhost\r\n250-PIPELINING\r\n250-SIZE {TAMANHO_MAXIMO_MENSAGEM}\r\n250-8BITMIME\r\n250-SMTPUTF8\r\n250 AUTH PLAIN LOGIN"
                );
                responder(&mut saida, &resposta).await?;
            }
            "HELO" => {
                remetente = None;
                destinatarios.clear();
                responder(&mut saida, "250 localhost").await?;
            }
            "AUTH" => {
                if autenticar(&mut leitor, &mut saida, argumento).await? {
                    responder(&mut saida, "235 2.7.0 Aceite").await?;
                }
            }
            "MAIL" => match endereco(argumento, "FROM:") {
                Some((_, parametros)) if tamanho_declarado(parametros) > TAMANHO_MAXIMO_MENSAGEM => {
                    responder(&mut saida, "552 5.3.4 Mensagem demasiado grande").await?;
                }
                Some((valor, _)) => {
                    remetente = Some(valor.to_owned());
                    destinatarios.clear();
                    responder(&mut saida, "250 2.1.0 OK").await?;
                }
                None => responder(&mut saida, "501 5.5.4 Sintaxe: MAIL FROM:<endereco>").await?,
            },
            "RCPT" if remetente.is_none() => {
                responder(&mut saida, "503 5.5.1 Falta MAIL FROM").await?;
            }
            "RCPT" => match endereco(argumento, "TO:") {
                Some((valor, _)) if !valor.is_empty() => {
                    destinatarios.push(valor.to_owned());
                    responder(&mut saida, "250 2.1.5 OK").await?;
                }
                _ => responder(&mut saida, "501 5.5.4 Sintaxe: RCPT TO:<endereco>").await?,
            },
            "DATA" if destinatarios.is_empty() => {
                responder(&mut saida, "503 5.5.1 Falta RCPT TO").await?;
            }
            "DATA" => {
                responder(&mut saida, "354 Termine com <CRLF>.<CRLF>").await?;
                match ler_dados(&mut leitor).await? {
                    Some(dados) => {
                        let recebida = Recebida {
                            remetente: remetente.take().unwrap_or_default(),
                            destinatarios: std::mem::take(&mut destinatarios),
                            dados,
                        };
                        let resposta = if canal.send(recebida).is_ok() {
                            "250 2.0.0 Mensagem recebida"
                        } else {
                            "451 4.3.0 A aplicação está a fechar"
                        };
                        responder(&mut saida, resposta).await?;
                    }
                    None => {
                        remetente = None;
                        destinatarios.clear();
                        responder(&mut saida, "552 5.3.4 Mensagem demasiado grande").await?;
                    }
                }
            }
            "RSET" => {
                remetente = None;
                destinatarios.clear();
                responder(&mut saida, "250 2.0.0 OK").await?;
            }
            "NOOP" => responder(&mut saida, "250 2.0.0 OK").await?,
            "VRFY" => responder(&mut saida, "252 2.5.0 Aceita qualquer endereço").await?,
            "QUIT" => return responder(&mut saida, "221 2.0.0 Adeus").await,
            _ => responder(&mut saida, "502 5.5.1 Comando não suportado").await?,
        }
    }
}

async fn responder<W: AsyncWrite + Unpin>(saida: &mut W, texto: &str) -> io::Result<()> {
    saida.write_all(format!("{texto}\r\n").as_bytes()).await?;
    saida.flush().await
}

/// Conclui a troca AUTH sem verificar nem guardar as credenciais.
async fn autenticar<R, W>(leitor: &mut R, saida: &mut W, argumento: &str) -> io::Result<bool>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut partes = argumento.split_whitespace();
    let mecanismo = partes.next().unwrap_or("").to_ascii_uppercase();
    let tem_inicial = partes.next().is_some();

    // "VXNlcm5hbWU6" e "UGFzc3dvcmQ6" são "Username:" e "Password:" em base64.
    let pedidos: &[&str] = match (mecanismo.as_str(), tem_inicial) {
        ("PLAIN", true) => &[],
        ("PLAIN", false) => &["334 "],
        ("LOGIN", true) => &["334 UGFzc3dvcmQ6"],
        ("LOGIN", false) => &["334 VXNlcm5hbWU6", "334 UGFzc3dvcmQ6"],
        _ => {
            responder(saida, "504 5.5.4 Mecanismo não suportado").await?;
            return Ok(false);
        }
    };
    for pedido in pedidos {
        responder(saida, pedido).await?;
        match ler_linha(leitor, LINHA_DE_COMANDO_MAXIMA).await? {
            Linha::Completa(bytes) if bytes != b"*" => {}
            _ => {
                responder(saida, "501 5.7.0 Autenticação cancelada").await?;
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Separa `FROM:<a@b> SIZE=10` em `a@b` e ` SIZE=10`.
fn endereco<'a>(argumento: &'a str, prefixo: &str) -> Option<(&'a str, &'a str)> {
    let inicio = argumento.get(..prefixo.len())?;
    if !inicio.eq_ignore_ascii_case(prefixo) {
        return None;
    }
    let resto = argumento[prefixo.len()..].trim_start();
    if let Some(resto) = resto.strip_prefix('<') {
        return resto.split_once('>');
    }
    let fim = resto.find(' ').unwrap_or(resto.len());
    (fim > 0).then(|| resto.split_at(fim))
}

fn tamanho_declarado(parametros: &str) -> usize {
    parametros
        .split_whitespace()
        .filter_map(|p| p.split_once('='))
        .find(|(nome, _)| nome.eq_ignore_ascii_case("SIZE"))
        .and_then(|(_, valor)| valor.parse().ok())
        .unwrap_or(0)
}

enum Linha {
    Completa(Vec<u8>),
    Longa,
    Fim,
}

/// Lê até `\n`, sem guardar mais do que `limite` bytes.
async fn ler_linha<R: AsyncBufRead + Unpin>(leitor: &mut R, limite: usize) -> io::Result<Linha> {
    let mut longa = false;
    loop {
        let mut bytes = Vec::new();
        let lidos = timeout(
            INATIVIDADE_SMTP,
            (&mut *leitor)
                .take(limite as u64)
                .read_until(b'\n', &mut bytes),
        )
        .await
        .map_err(|_| io::ErrorKind::TimedOut)??;
        if lidos == 0 {
            return Ok(Linha::Fim);
        }
        if bytes.last() == Some(&b'\n') {
            if longa {
                return Ok(Linha::Longa);
            }
            bytes.pop();
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            return Ok(Linha::Completa(bytes));
        }
        if lidos < limite {
            return Ok(Linha::Fim); // ligação cortada a meio da linha
        }
        longa = true;
    }
}

/// Lê o corpo até à linha `.` e retira o ponto duplicado (RFC 5321, 4.5.2).
/// Devolve `None` se a mensagem ultrapassar o limite.
async fn ler_dados<R: AsyncBufRead + Unpin>(leitor: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut dados = Vec::new();
    let mut excedeu = false;
    loop {
        match ler_linha(leitor, TAMANHO_MAXIMO_MENSAGEM).await? {
            Linha::Fim => return Err(io::ErrorKind::UnexpectedEof.into()),
            Linha::Longa => excedeu = true,
            Linha::Completa(linha) if linha == b"." => return Ok((!excedeu).then_some(dados)),
            Linha::Completa(linha) => {
                let linha = linha.strip_prefix(b".").unwrap_or(&linha);
                excedeu |= dados.len() + linha.len() + 2 > TAMANHO_MAXIMO_MENSAGEM;
                if excedeu {
                    dados = Vec::new();
                } else {
                    dados.extend_from_slice(linha);
                    dados.extend_from_slice(b"\r\n");
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_enderecos_do_envelope() {
        assert_eq!(
            endereco("FROM:<a@b.pt> SIZE=10", "FROM:"),
            Some(("a@b.pt", " SIZE=10"))
        );
        assert_eq!(endereco("from: <a@b.pt>", "FROM:"), Some(("a@b.pt", "")));
        assert_eq!(endereco("FROM:<>", "FROM:"), Some(("", "")));
        assert_eq!(endereco("TO:a@b.pt", "TO:"), Some(("a@b.pt", "")));
        assert_eq!(endereco("TO:", "TO:"), None);
        assert_eq!(endereco("ção", "TO:"), None);
    }

    #[test]
    fn le_o_tamanho_declarado() {
        assert_eq!(tamanho_declarado(" BODY=8BITMIME size=42"), 42);
        assert_eq!(tamanho_declarado(""), 0);
    }
}
