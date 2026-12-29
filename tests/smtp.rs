//! Envia por SMTP real (TCP em localhost) e verifica o que chega.

use std::time::Duration;

use inboxide::{
    exemplos::Exemplo,
    mensagem::Mensagem,
    limites::TAMANHO_MAXIMO_MENSAGEM,
    smtp::{Recebida, servir},
};
use lettre::{
    Message, SmtpTransport, Transport,
    message::{Attachment, MultiPart, SinglePart, header::ContentType},
    transport::smtp::authentication::Credentials,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::mpsc::{UnboundedReceiver, unbounded_channel},
};

async fn arrancar() -> (u16, UnboundedReceiver<Recebida>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let porta = listener.local_addr().unwrap().port();
    let (tx, rx) = unbounded_channel();
    tokio::spawn(servir(listener, tx));
    (porta, rx)
}

async fn receber(rx: &mut UnboundedReceiver<Recebida>) -> Recebida {
    tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap()
        .unwrap()
}

async fn conversa(porta: u16, envio: &[u8]) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).await.unwrap();
    stream.write_all(envio).await.unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).await.unwrap();
    resposta
}

#[tokio::test(flavor = "multi_thread")]
async fn recebe_mensagem_completa_com_autenticacao() {
    let (porta, mut rx) = arrancar().await;
    let imagem =
        Attachment::new_inline("logo".into()).body(vec![1u8, 2, 3], "image/png".parse().unwrap());
    let anexo = Attachment::new("relatório.pdf".into())
        .body(vec![0u8; 100], "application/pdf".parse().unwrap());
    let email = Message::builder()
        .from("Loja <loja@exemplo.pt>".parse().unwrap())
        .to("Ana <ana@exemplo.pt>".parse().unwrap())
        .bcc("oculto@exemplo.pt".parse().unwrap())
        .subject("Confirmação da encomenda nº 42 ✓")
        .multipart(
            MultiPart::mixed()
                .multipart(
                    MultiPart::alternative()
                        .singlepart(SinglePart::plain("Olá, Ana.\r\n.linha com ponto\r\n".to_owned()))
                        .multipart(
                            MultiPart::related()
                                .singlepart(SinglePart::html(r#"<p>Olá</p><img src="cid:logo"><a href="https://exemplo.pt/ok">Ver</a>"#.to_owned()))
                                .singlepart(imagem),
                        ),
                )
                .singlepart(anexo),
        )
        .unwrap();
    tokio::task::spawn_blocking(move || {
        SmtpTransport::builder_dangerous("127.0.0.1")
            .port(porta)
            .credentials(Credentials::new("qualquer".into(), "coisa".into()))
            .build()
            .send(&email)
            .unwrap();
    })
    .await
    .unwrap();

    let msg = Mensagem::ler(1, time::OffsetDateTime::UNIX_EPOCH, receber(&mut rx).await);
    assert_eq!(msg.assunto, "Confirmação da encomenda nº 42 ✓");
    assert_eq!(msg.de, "Loja <loja@exemplo.pt>");
    assert_eq!(msg.para, ["Ana <ana@exemplo.pt>"]);
    assert_eq!(msg.bcc, ["oculto@exemplo.pt"]);
    assert!(msg.texto.as_ref().unwrap().contains("\n.linha com ponto"));
    assert!(
        msg.html
            .as_ref()
            .unwrap()
            .contains("data:image/png;base64,AQID")
    );
    assert_eq!(msg.ligacoes, ["https://exemplo.pt/ok"]);
    let pdf = msg
        .anexos
        .iter()
        .find(|a| a.nome == "relatório.pdf")
        .unwrap();
    assert_eq!((pdf.tipo.as_str(), pdf.tamanho), ("application/pdf", 100));
    assert!(msg.corresponde("ENCOMENDA") && !msg.corresponde("inexistente"));
}

#[tokio::test]
async fn texto_simples_nao_ganha_html() {
    let (porta, mut rx) = arrancar().await;
    let email = Message::builder()
        .from("a@b.pt".parse().unwrap())
        .to("c@d.pt".parse().unwrap())
        .header(ContentType::TEXT_PLAIN)
        .body("só texto".to_owned())
        .unwrap();
    tokio::task::spawn_blocking(move || {
        SmtpTransport::builder_dangerous("127.0.0.1")
            .port(porta)
            .build()
            .send(&email)
            .unwrap()
    })
    .await
    .unwrap();
    let msg = Mensagem::ler(1, time::OffsetDateTime::UNIX_EPOCH, receber(&mut rx).await);
    assert_eq!(msg.html, None);
    assert_eq!(msg.texto.unwrap().trim(), "só texto");
}

#[tokio::test]
async fn varias_mensagens_na_mesma_ligacao_e_comandos_em_serie() {
    let (porta, mut rx) = arrancar().await;
    let uma =
        "MAIL FROM:<a@b.pt>\r\nRCPT TO:<c@d.pt>\r\nDATA\r\nSubject: x\r\n\r\n..ponto\r\n.\r\n";
    let resposta = conversa(porta, format!("EHLO x\r\n{uma}{uma}QUIT\r\n").as_bytes()).await;
    assert_eq!(resposta.matches("250 2.0.0 Mensagem recebida").count(), 2);
    assert!(resposta.ends_with("221 2.0.0 Adeus\r\n"));
    for _ in 0..2 {
        assert_eq!(
            receber(&mut rx).await.dados,
            b"Subject: x\r\n\r\n.ponto\r\n"
        );
    }
}

#[tokio::test]
async fn recusa_comandos_fora_de_ordem() {
    let (porta, _rx) = arrancar().await;
    let longa = "X".repeat(20_000);
    let r = conversa(
        porta,
        format!("DATA\r\nRCPT TO:<a@b.pt>\r\nMAIL a\r\nSTARTTLS\r\n{longa}\r\nNOOP\r\nQUIT\r\n")
            .as_bytes(),
    )
    .await;
    let codigos: Vec<_> = r.lines().map(|l| &l[..3]).collect();
    assert_eq!(
        codigos,
        ["220", "503", "503", "501", "502", "500", "250", "221"]
    );
}

#[tokio::test]
async fn recusa_mensagem_grande_e_continua_a_funcionar() {
    let (porta, mut rx) = arrancar().await;
    let mut envio = b"MAIL FROM:<a@b.pt>\r\nRCPT TO:<c@d.pt>\r\nDATA\r\n".to_vec();
    let linha = [&[b'x'; 998][..], b"\r\n"].concat();
    for _ in 0..TAMANHO_MAXIMO_MENSAGEM / 1000 + 2 {
        envio.extend_from_slice(&linha);
    }
    envio.extend_from_slice(b".\r\nMAIL FROM:<a@b.pt> SIZE=99999999\r\nMAIL FROM:<a@b.pt>\r\nRCPT TO:<c@d.pt>\r\nDATA\r\nok\r\n.\r\nQUIT\r\n");
    let resposta = conversa(porta, &envio).await;
    assert_eq!(resposta.matches("552 ").count(), 2);
    assert_eq!(receber(&mut rx).await.dados, b"ok\r\n");
}

#[tokio::test]
async fn os_exemplos_chegam_como_anunciado() {
    let (porta, mut rx) = arrancar().await;
    for exemplo in Exemplo::TODOS {
        let id = exemplo.enviar(porta).await.unwrap();
        let total = if exemplo == Exemplo::Serie { 10 } else { 1 };
        let mut chegadas = Vec::new();
        for _ in 0..total {
            let recebida = receber(&mut rx).await;
            chegadas.push(Mensagem::ler(1, time::OffsetDateTime::UNIX_EPOCH, recebida));
        }
        let msg = chegadas.last().unwrap();
        assert!(!id.is_empty() && msg.fonte.contains(&id), "{exemplo:?}");
        assert!(msg.texto.is_some(), "{exemplo:?}");
        match exemplo {
            Exemplo::Texto => assert_eq!(msg.html, None),
            Exemplo::Html => assert_eq!(msg.ligacoes.len(), 1),
            Exemplo::Anexos => {
                let nomes: Vec<_> = msg.anexos.iter().map(|a| a.nome.as_str()).collect();
                assert_eq!(nomes, ["condições.txt", "fatura.pdf", "imagem.png"]);
            }
            Exemplo::Destinatarios => {
                assert_eq!((msg.para.len(), msg.cc.len()), (2, 1));
                assert_eq!(msg.bcc, ["auditoria@exemplo.pt"]);
            }
            Exemplo::SemAssunto => assert_eq!(msg.assunto, ""),
            Exemplo::Serie => assert_eq!(msg.assunto, "Notificação 10 de 10"),
        }
    }
    assert!(rx.try_recv().is_err());
}
