//! Converte os bytes recebidos no que a janela mostra.

use std::{borrow::Cow, sync::Arc};

use base64::{Engine, prelude::BASE64_STANDARD};
use mail_parser::{MessageParser, PartKind};
use time::OffsetDateTime;

use crate::smtp::Recebida;

#[derive(Debug, Clone, PartialEq)]
pub struct Anexo {
    /// Vazio quando a mensagem não indica um nome.
    pub nome: String,
    pub tipo: String,
    pub tamanho: usize,
    pub conteudo: Conteudo,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Conteudo {
    /// Partes `text/*`, já convertidas para UTF-8 a partir do charset declarado.
    Texto(Arc<str>),
    Binario(Arc<Vec<u8>>),
}

/// Como a janela mostra um anexo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Previa {
    Pdf,
    /// Tipo MIME a usar no endereço `data:`.
    Imagem(&'static str),
    Texto,
    Nenhuma,
}

impl Anexo {
    pub fn previa(&self) -> Previa {
        if matches!(self.conteudo, Conteudo::Texto(_)) {
            return Previa::Texto;
        }
        // Muitos programas enviam tudo como octet-stream: nesse caso vale a extensão.
        match previa_do_tipo(&self.tipo.to_ascii_lowercase()) {
            Previa::Nenhuma => previa_da_extensao(&self.nome),
            previa => previa,
        }
    }

    pub fn texto(&self) -> Cow<'_, str> {
        match &self.conteudo {
            Conteudo::Texto(texto) => Cow::Borrowed(texto),
            Conteudo::Binario(dados) => String::from_utf8_lossy(dados),
        }
    }
}

fn previa_do_tipo(tipo: &str) -> Previa {
    match tipo {
        "application/pdf" | "application/x-pdf" => Previa::Pdf,
        "image/png" => Previa::Imagem("image/png"),
        "image/jpeg" | "image/jpg" | "image/pjpeg" => Previa::Imagem("image/jpeg"),
        "image/gif" => Previa::Imagem("image/gif"),
        "image/webp" => Previa::Imagem("image/webp"),
        "image/avif" => Previa::Imagem("image/avif"),
        "image/bmp" | "image/x-ms-bmp" => Previa::Imagem("image/bmp"),
        "image/x-icon" | "image/vnd.microsoft.icon" => Previa::Imagem("image/x-icon"),
        // Dentro de <img>, um SVG não corre scripts nem faz pedidos de rede.
        "image/svg+xml" => Previa::Imagem("image/svg+xml"),
        "application/json"
        | "application/xml"
        | "application/javascript"
        | "application/yaml"
        | "application/x-yaml"
        | "application/toml"
        | "application/sql"
        | "application/x-sh"
        | "message/rfc822" => Previa::Texto,
        _ if tipo.starts_with("text/") || tipo.ends_with("+json") || tipo.ends_with("+xml") => {
            Previa::Texto
        }
        _ => Previa::Nenhuma,
    }
}

fn previa_da_extensao(nome: &str) -> Previa {
    let Some((_, extensao)) = nome.rsplit_once('.') else {
        return Previa::Nenhuma;
    };
    match extensao.to_ascii_lowercase().as_str() {
        "pdf" => Previa::Pdf,
        "png" => Previa::Imagem("image/png"),
        "jpg" | "jpeg" => Previa::Imagem("image/jpeg"),
        "gif" => Previa::Imagem("image/gif"),
        "webp" => Previa::Imagem("image/webp"),
        "avif" => Previa::Imagem("image/avif"),
        "bmp" => Previa::Imagem("image/bmp"),
        "ico" => Previa::Imagem("image/x-icon"),
        "svg" => Previa::Imagem("image/svg+xml"),
        "txt" | "log" | "csv" | "tsv" | "md" | "json" | "xml" | "yaml" | "yml" | "toml" | "ini"
        | "html" | "htm" | "css" | "js" | "ts" | "sql" | "sh" | "ps1" | "eml" | "ics" | "vcf" => {
            Previa::Texto
        }
        _ => Previa::Nenhuma,
    }
}

#[derive(Debug, Clone)]
pub struct Mensagem {
    pub id: u64,
    pub recebida_em: OffsetDateTime,
    pub assunto: String,
    pub de: String,
    pub para: Vec<String>,
    pub cc: Vec<String>,
    /// Destinatários do envelope que não estão nos cabeçalhos To e Cc.
    pub bcc: Vec<String>,
    pub texto: Option<String>,
    pub html: Option<String>,
    pub ligacoes: Vec<String>,
    pub anexos: Vec<Anexo>,
    pub fonte: String,
    pub tamanho: usize,
}

/// Uma mensagem não muda depois de recebida, por isso basta comparar o id.
impl PartialEq for Mensagem {
    fn eq(&self, outra: &Self) -> bool {
        self.id == outra.id
    }
}

impl Mensagem {
    pub fn ler(id: u64, recebida_em: OffsetDateTime, recebida: Recebida) -> Self {
        let Recebida {
            remetente,
            destinatarios,
            dados,
        } = recebida;
        let mut msg = Self {
            id,
            recebida_em,
            assunto: String::new(),
            de: remetente,
            para: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            texto: None,
            html: None,
            ligacoes: Vec::new(),
            anexos: Vec::new(),
            fonte: String::from_utf8_lossy(&dados).into_owned(),
            tamanho: dados.len(),
        };
        let mut visiveis: Vec<String> = Vec::new();

        if let Some(lida) = MessageParser::default().parse(&dados) {
            msg.assunto = lida.subject().unwrap_or_default().trim().to_owned();
            if let Some(de) = lida.from().and_then(|l| l.first()) {
                msg.de = formatar(de.name(), de.address());
            }
            for (lista, destino) in [(lida.to(), &mut msg.para), (lida.cc(), &mut msg.cc)] {
                for caixa in lista.iter().flat_map(|l| l.mailboxes()) {
                    destino.push(formatar(caixa.name(), caixa.address()));
                    visiveis.extend(caixa.address().map(str::to_lowercase));
                }
            }

            // Só conta como HTML ou texto o que a mensagem traz de facto: a biblioteca
            // também converte um formato no outro.
            let html: Vec<_> = lida
                .html_body()
                .filter(|p| matches!(p.kind(), PartKind::Html))
                .filter_map(|p| p.text())
                .collect();
            let texto: Vec<_> = lida
                .text_body()
                .filter(|p| matches!(p.kind(), PartKind::Text))
                .filter_map(|p| p.text())
                .collect();
            msg.texto = (!texto.is_empty()).then(|| texto.join("\n"));

            if !html.is_empty() {
                let mut html = html.join("\n");
                msg.ligacoes = extrair_ligacoes(&html);
                let mut com_cid: Vec<_> = lida
                    .parts()
                    .filter_map(|p| Some((p.content_id()?.trim_matches(['<', '>']), p)))
                    .collect();
                // Do mais longo para o mais curto: "cid:logo" não pode trocar parte de "cid:logo2".
                com_cid.sort_by_key(|(cid, _)| std::cmp::Reverse(cid.len()));
                for (cid, parte) in com_cid {
                    let referencia = format!("cid:{cid}");
                    if html.contains(&referencia) {
                        let dados = BASE64_STANDARD.encode(parte.decoded());
                        html = html.replace(
                            &referencia,
                            &format!("data:{};base64,{dados}", tipo(&parte)),
                        );
                    }
                }
                msg.html = Some(html);
            }

            msg.anexos = lida
                .attachments()
                .map(|parte| Anexo {
                    nome: parte.attachment_name().unwrap_or_default().to_owned(),
                    tipo: tipo(&parte),
                    tamanho: parte.decoded_len(),
                    conteudo: match parte.kind() {
                        PartKind::Text | PartKind::Html => {
                            Conteudo::Texto(parte.text().unwrap_or_default().into())
                        }
                        _ => Conteudo::Binario(Arc::new(parte.decoded().into_owned())),
                    },
                })
                .collect();
        }

        msg.bcc = destinatarios
            .into_iter()
            .filter(|d| !visiveis.contains(&d.to_lowercase()))
            .collect();
        msg
    }

    pub fn corresponde(&self, pesquisa: &str) -> bool {
        let pesquisa = pesquisa.trim().to_lowercase();
        pesquisa.is_empty()
            || [&self.assunto, &self.de]
                .into_iter()
                .chain(&self.para)
                .chain(&self.cc)
                .chain(&self.bcc)
                .chain(&self.texto)
                .any(|campo| campo.to_lowercase().contains(&pesquisa))
    }
}

/// Barras de scroll como as da aplicação, que não chegam à iframe. O fundo é sempre branco.
const BARRAS_DE_SCROLL: &str = "<style>::-webkit-scrollbar{width:8px;height:8px}\
    ::-webkit-scrollbar-track,::-webkit-scrollbar-corner{background:transparent}\
    ::-webkit-scrollbar-thumb{min-width:32px;min-height:32px;border:2px solid transparent;border-radius:9999px;background:#b5b5b5 content-box}\
    ::-webkit-scrollbar-thumb:hover{border-width:1px;background-color:#737373}</style>";

/// Documento para a iframe isolada. A política impede pedidos de rede, a menos que
/// a pessoa escolha carregar o conteúdo remoto.
pub fn documento_isolado(html: &str, remoto: bool) -> String {
    let origem = if remoto { " http: https:" } else { "" };
    format!(
        "<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; \
         img-src data:{origem}; font-src data:{origem}; style-src 'unsafe-inline'{origem}\"><base target=\"_blank\">{BARRAS_DE_SCROLL}{html}"
    )
}

/// Diz se o HTML tenta carregar imagens, tipos de letra ou estilos da rede.
pub fn tem_conteudo_remoto(html: &str) -> bool {
    let html = html.to_ascii_lowercase();
    [
        "src=\"http",
        "src='http",
        "src=http",
        "src=\"//",
        "src='//",
        "src=//",
        "srcset=\"http",
        "background=\"http",
        "url(http",
        "url('http",
        "url(\"http",
        "url(//",
        "url('//",
        "url(\"//",
        "<link",
        "@import",
    ]
    .iter()
    .any(|marca| html.contains(marca))
}

fn formatar(nome: Option<&str>, endereco: Option<&str>) -> String {
    match (nome, endereco) {
        (Some(nome), Some(endereco)) => format!("{nome} <{endereco}>"),
        (Some(unico), None) | (None, Some(unico)) => unico.to_owned(),
        (None, None) => String::new(),
    }
}

fn tipo(parte: &mail_parser::MessagePart<'_>) -> String {
    parte.content_type().map_or_else(
        || "application/octet-stream".to_owned(),
        |t| format!("{}/{}", t.ctype(), t.subtype().unwrap_or("octet-stream")),
    )
}

fn extrair_ligacoes(html: &str) -> Vec<String> {
    let minusculas = html.to_ascii_lowercase(); // mantém as posições dos bytes
    let mut ligacoes = Vec::new();
    for (posicao, marca) in minusculas.match_indices("href=") {
        let resto = &html[posicao + marca.len()..];
        let valor = match resto.chars().next() {
            Some(aspa @ ('"' | '\'')) => resto[1..].split(aspa).next(),
            _ => resto.split(|c: char| c.is_whitespace() || c == '>').next(),
        };
        let valor = valor.unwrap_or_default().trim().replace("&amp;", "&");
        let esquema = valor.to_ascii_lowercase();
        if ["http://", "https://", "mailto:"]
            .iter()
            .any(|e| esquema.starts_with(e))
            && !ligacoes.contains(&valor)
        {
            ligacoes.push(valor);
        }
    }
    ligacoes
}

#[cfg(test)]
mod testes {
    use super::*;

    fn anexo(nome: &str, tipo: &str) -> Anexo {
        Anexo {
            nome: nome.into(),
            tipo: tipo.into(),
            tamanho: 1,
            conteudo: Conteudo::Binario(Arc::new(vec![b'x'])),
        }
    }

    #[test]
    fn escolhe_a_previa_pelo_tipo_e_depois_pela_extensao() {
        let casos = [
            ("a.bin", "application/pdf", Previa::Pdf),
            ("a.PDF", "application/octet-stream", Previa::Pdf),
            ("a", "IMAGE/PNG", Previa::Imagem("image/png")),
            (
                "f.jpeg",
                "application/octet-stream",
                Previa::Imagem("image/jpeg"),
            ),
            ("d", "application/problem+json", Previa::Texto),
            ("servidor.log", "application/octet-stream", Previa::Texto),
            ("a.zip", "application/zip", Previa::Nenhuma),
            ("pdf", "application/octet-stream", Previa::Nenhuma),
        ];
        for (nome, tipo, esperada) in casos {
            assert_eq!(anexo(nome, tipo).previa(), esperada, "{nome} {tipo}");
        }
    }

    #[test]
    fn guarda_o_conteudo_dos_anexos() {
        let dados = concat!(
            "Content-Type: multipart/mixed; boundary=b\r\n\r\n",
            "--b\r\nContent-Type: text/plain\r\n\r\ncorpo\r\n",
            "--b\r\nContent-Type: text/csv; charset=iso-8859-1\r\nContent-Disposition: attachment; filename=a.csv\r\nContent-Transfer-Encoding: base64\r\n\r\n4+c=\r\n",
            "--b\r\nContent-Type: image/png\r\nContent-Disposition: attachment\r\nContent-Transfer-Encoding: base64\r\n\r\nAQID\r\n",
            "--b\r\nContent-Type: message/rfc822\r\nContent-Disposition: attachment; filename=c.eml\r\n\r\nSubject: dentro\r\n\r\nola\r\n",
            "--b--\r\n"
        );
        let recebida = Recebida {
            remetente: "a@b.pt".into(),
            destinatarios: vec!["c@d.pt".into()],
            dados: dados.into(),
        };
        let anexos = Mensagem::ler(1, OffsetDateTime::UNIX_EPOCH, recebida).anexos;
        assert_eq!(anexos.len(), 3);
        assert_eq!(anexos[0].texto(), "ãç");
        assert_eq!(anexos[1].nome, "");
        assert_eq!(
            anexos[1].conteudo,
            Conteudo::Binario(Arc::new(vec![1, 2, 3]))
        );
        assert_eq!(anexos[2].previa(), Previa::Texto);
        assert!(anexos[2].texto().contains("Subject: dentro"));
    }

    #[test]
    fn extrai_ligacoes_sem_repetir() {
        let html = r##"<a href="https://a.pt/?x=1&amp;y=2">é</a><A HREF='https://a.pt/?x=1&y=2'>b</A>
                      <a href=http://b.pt>c</a><a href="javascript:alert(1)">d</a><a href="#e">e</a>"##;
        assert_eq!(
            extrair_ligacoes(html),
            ["https://a.pt/?x=1&y=2", "http://b.pt"]
        );
    }

    #[test]
    fn so_permite_rede_quando_pedido() {
        assert!(!documento_isolado("<p>", false).contains("https:"));
        assert!(documento_isolado("<p>", true).contains("https:"));
        assert!(tem_conteudo_remoto(r#"<img src="https://a.pt/x.png">"#));
        assert!(tem_conteudo_remoto(r#"<img src="//a.pt/x.png">"#));
        assert!(!tem_conteudo_remoto(r#"<a href="https://a.pt">x</a>"#));
    }

    #[test]
    fn mostra_mensagens_sem_cabecalhos() {
        let recebida = Recebida {
            remetente: "a@b.pt".into(),
            destinatarios: vec!["c@d.pt".into()],
            dados: "\r\nolá\r\n".into(),
        };
        let msg = Mensagem::ler(1, OffsetDateTime::UNIX_EPOCH, recebida);
        assert_eq!((msg.de.as_str(), msg.bcc.len()), ("a@b.pt", 1));
    }

    #[test]
    fn cid_curto_nao_corta_outro_mais_longo() {
        let dados = concat!(
            "Content-Type: multipart/related; boundary=b\r\n\r\n",
            "--b\r\nContent-Type: text/html\r\n\r\n<img src=\"cid:logo2\"><img src=\"cid:logo\">\r\n",
            "--b\r\nContent-Type: image/png\r\nContent-ID: <logo>\r\nContent-Transfer-Encoding: base64\r\n\r\nAQID\r\n",
            "--b\r\nContent-Type: image/gif\r\nContent-ID: <logo2>\r\nContent-Transfer-Encoding: base64\r\n\r\nBAUG\r\n",
            "--b--\r\n"
        );
        let recebida = Recebida {
            remetente: "a@b.pt".into(),
            destinatarios: vec!["c@d.pt".into()],
            dados: dados.into(),
        };
        let html = Mensagem::ler(1, OffsetDateTime::UNIX_EPOCH, recebida)
            .html
            .unwrap();
        assert!(html.contains("data:image/gif;base64,BAUG\""), "{html}");
        assert!(html.contains("data:image/png;base64,AQID\""), "{html}");
        assert!(!html.contains("cid:"), "{html}");
    }
}
