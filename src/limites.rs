//! Limites fixos da aplicação, num só sítio. As preferências do utilizador ficam em `definicoes`.

use std::time::Duration;

/// Tamanho máximo de uma mensagem, anunciado no SMTP (`SIZE`) e aplicado à entrega.
pub const TAMANHO_MAXIMO_MENSAGEM: usize = 25 * 1024 * 1024;
/// Tamanho máximo de uma linha de comando SMTP.
pub const LINHA_DE_COMANDO_MAXIMA: usize = 8 * 1024;
/// Tempo sem atividade até fechar a ligação SMTP.
pub const INATIVIDADE_SMTP: Duration = Duration::from_secs(300);

/// Largura da imagem de cada página de PDF, para continuar nítida com zoom.
pub const LARGURA_PAGINA_PDF: f32 = 1600.0;
/// Limite de cada lado, para uma página com medidas absurdas não esgotar a memória.
pub const LADO_MAXIMO_PAGINA_PDF: f32 = 4000.0;

/// Mostrar uma fonte de vários MB bloqueia a janela.
pub const TEXTO_VISIVEL: usize = 200_000;

/// Tempo de espera por mais mensagens, para um envio em série dar uma só notificação.
pub const ESPERA_DAS_NOTIFICACOES: Duration = Duration::from_millis(700);
/// Caracteres de cada linha de uma notificação.
pub const TEXTO_DA_NOTIFICACAO: usize = 150;
