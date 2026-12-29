//! O que configurar noutros projetos para os e-mails chegarem a esta aplicação.

/// Onde corre o projeto que envia os e-mails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Local {
    EsteComputador,
    Docker,
    Wsl,
}

impl Local {
    pub const TODOS: [Self; 3] = [Self::EsteComputador, Self::Docker, Self::Wsl];

    pub fn servidor(self) -> &'static str {
        match self {
            // No WSL 2 só funciona com networkingMode=mirrored.
            Self::EsteComputador | Self::Wsl => "127.0.0.1",
            Self::Docker => "host.docker.internal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projeto {
    Laravel,
    Symfony,
    Django,
    DjangoAntigo,
    Rails,
    Nodemailer,
    SpringBoot,
    DotNet,
    Rust,
}

impl Projeto {
    pub const TODOS: [Self; 9] = [
        Self::Laravel,
        Self::Symfony,
        Self::Django,
        Self::DjangoAntigo,
        Self::Rails,
        Self::Nodemailer,
        Self::SpringBoot,
        Self::DotNet,
        Self::Rust,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Self::Laravel => "Laravel",
            Self::Symfony => "Symfony",
            Self::Django => "Django 6.1+",
            Self::DjangoAntigo => "Django ≤ 6.0",
            Self::Rails => "Ruby on Rails",
            Self::Nodemailer => "Node.js (Nodemailer)",
            Self::SpringBoot => "Spring Boot",
            Self::DotNet => ".NET (MailKit)",
            Self::Rust => "Rust (lettre)",
        }
    }

    /// Ficheiro onde o texto costuma ficar.
    pub fn ficheiro(self) -> &'static str {
        match self {
            Self::Laravel => ".env",
            Self::Symfony => ".env.local",
            Self::Django | Self::DjangoAntigo => "settings.py",
            Self::Rails => "config/environments/development.rb",
            Self::Nodemailer => "mailer.js",
            Self::SpringBoot => "src/main/resources/application.properties",
            Self::DotNet => "Program.cs",
            Self::Rust => "src/main.rs",
        }
    }

    pub fn configuracao(self, servidor: &str, porta: u16) -> String {
        match self {
            Self::Laravel => format!(
                "MAIL_MAILER=smtp
MAIL_SCHEME=null
MAIL_HOST={servidor}
MAIL_PORT={porta}
MAIL_USERNAME=null
MAIL_PASSWORD=null"
            ),
            Self::Symfony => format!("MAILER_DSN=smtp://{servidor}:{porta}"),
            Self::Django => format!(
                r#"MAILERS = {{
    "default": {{
        "BACKEND": "django.core.mail.backends.smtp.EmailBackend",
        "OPTIONS": {{"host": "{servidor}", "port": {porta}}},
    }},
}}"#
            ),
            Self::DjangoAntigo => format!(
                r#"EMAIL_BACKEND = "django.core.mail.backends.smtp.EmailBackend"
EMAIL_HOST = "{servidor}"
EMAIL_PORT = {porta}
EMAIL_USE_TLS = False"#
            ),
            Self::Rails => format!(
                r#"config.action_mailer.delivery_method = :smtp
config.action_mailer.perform_deliveries = true
config.action_mailer.smtp_settings = {{ address: "{servidor}", port: {porta} }}"#
            ),
            Self::Nodemailer => format!(
                r#"import nodemailer from "nodemailer";

export const mailer = nodemailer.createTransport({{
  host: "{servidor}",
  port: {porta},
  secure: false,
}});"#
            ),
            Self::SpringBoot => {
                format!("spring.mail.host={servidor}\nspring.mail.port={porta}")
            }
            Self::DotNet => format!(
                r#"using MailKit.Net.Smtp;
using MailKit.Security;

using var client = new SmtpClient();
await client.ConnectAsync("{servidor}", {porta}, SecureSocketOptions.None);"#
            ),
            Self::Rust => format!(
                r#"let mailer = lettre::SmtpTransport::builder_dangerous("{servidor}")
    .port({porta})
    .build();"#
            ),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_configuracao_usa_o_servidor_e_a_porta() {
        for projeto in Projeto::TODOS {
            for local in Local::TODOS {
                let texto = projeto.configuracao(local.servidor(), 2525);
                assert!(texto.contains(local.servidor()), "{texto}");
                assert!(texto.contains("2525"), "{texto}");
                assert!(
                    !texto.contains("{{") && !texto.contains("}}\""),
                    "chavetas a mais: {texto}"
                );
            }
        }
    }
}
