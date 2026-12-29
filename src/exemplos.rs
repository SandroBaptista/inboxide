//! E-mails de exemplo, enviados por SMTP ao servidor desta aplicação.

use std::{error::Error, time::Duration};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Attachment, MultiPart, SinglePart, header::ContentType},
};

type Resultado<T> = Result<T, Box<dyn Error + Send + Sync>>;

const HTML: &str = r#"<div style="font-family:sans-serif;max-width:480px;margin:auto;padding:24px">
  <h1 style="color:#2563eb">Olá, Ana!</h1>
  <p>A sua conta está pronta. Confirme o endereço de e-mail para começar.</p>
  <p><a href="https://exemplo.pt/confirmar?codigo=123" style="background:#2563eb;color:#fff;padding:10px 16px;border-radius:6px;text-decoration:none">Confirmar conta</a></p>
  <img src="https://exemplo.pt/logo.png" alt="Logótipo remoto">
</div>"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exemplo {
    Texto,
    Html,
    Anexos,
    Destinatarios,
    SemAssunto,
    Serie,
}

impl Exemplo {
    pub const TODOS: [Self; 6] = [
        Self::Texto,
        Self::Html,
        Self::Anexos,
        Self::Destinatarios,
        Self::SemAssunto,
        Self::Serie,
    ];

    fn mensagens(self) -> Resultado<Vec<Message>> {
        let base = || -> Resultado<_> {
            Ok(Message::builder()
                .message_id(None)
                .from("Loja de Exemplo <loja@exemplo.pt>".parse()?)
                .to("Ana Silva <ana@exemplo.pt>".parse()?))
        };
        let texto = |corpo: &str| SinglePart::plain(corpo.to_owned());
        let alternativa = || {
            MultiPart::alternative()
                .singlepart(texto(
                    "Olá, Ana!\n\nConfirme a conta: https://exemplo.pt/confirmar?codigo=123\n",
                ))
                .singlepart(SinglePart::html(HTML.to_owned()))
        };
        let anexo = |nome: &str, tipo: &str, dados: &[u8]| -> Resultado<_> {
            Ok(Attachment::new(nome.to_owned()).body(dados.to_vec(), ContentType::parse(tipo)?))
        };

        Ok(match self {
            Self::Texto => vec![base()?.subject("Código de acesso: 482 913").singlepart(texto(
                "Olá, Ana!\n\nO seu código de acesso é 482 913.\nO código é válido durante 10 minutos.\n",
            ))?],
            Self::Html => vec![
                base()?
                    .subject("Confirmação da conta ✓")
                    .multipart(alternativa())?,
            ],
            Self::Anexos => vec![
                base()?.subject("A sua fatura de dezembro").multipart(
                    MultiPart::mixed()
                        .multipart(alternativa())
                        .singlepart(anexo(
                            "condições.txt",
                            "text/plain; charset=utf-8",
                            "Condições de venda de exemplo.\n".as_bytes(),
                        )?)
                        .singlepart(anexo(
                            "fatura.pdf",
                            "application/pdf",
                            include_bytes!("../examples/anexos/fatura.pdf"),
                        )?)
                        .singlepart(anexo(
                            "imagem.png",
                            "image/png",
                            include_bytes!("../examples/anexos/imagem.png"),
                        )?),
                )?,
            ],
            Self::Destinatarios => vec![
                base()?
                    .to("Rui Costa <rui@exemplo.pt>".parse()?)
                    .cc("Equipa <equipa@exemplo.pt>".parse()?)
                    .bcc("auditoria@exemplo.pt".parse()?)
                    .subject("Reunião de equipa às 15h")
                    .singlepart(texto("Olá a todos!\n\nA reunião é às 15h, na sala 2.\n"))?,
            ],
            Self::SemAssunto => {
                vec![base()?.singlepart(texto("Este e-mail não tem assunto.\n"))?]
            }
            Self::Serie => (1..=10)
                .map(|n| {
                    Ok(base()?
                        .subject(format!("Notificação {n} de 10"))
                        .singlepart(texto(&format!("Esta é a notificação número {n}.\n")))?)
                })
                .collect::<Resultado<_>>()?,
        })
    }

    /// Envia para `127.0.0.1` e devolve o Message-ID da última mensagem.
    pub async fn enviar(self, porta: u16) -> Resultado<String> {
        let cliente = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
            .port(porta)
            .timeout(Some(Duration::from_secs(10)))
            .build();
        let mut ultimo = String::new();
        for mensagem in self.mensagens()? {
            ultimo = mensagem
                .headers()
                .get_raw("Message-ID")
                .unwrap_or_default()
                .to_owned();
            cliente.send(mensagem).await?;
        }
        Ok(ultimo)
    }
}
