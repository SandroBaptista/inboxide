// Em release, o Windows não abre uma consola atrás da janela.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anexos;
mod app;
mod bandeja;
mod barras;
mod copiar;
mod ecra_definicoes;
mod ecra_ligacao;
mod ecra_testes;
mod icons;
mod instancia;
mod notificacoes;
mod preferencias;
mod ui;

use std::sync::OnceLock;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use inboxide::definicoes::validar_porta;
use time::UtcOffset;

/// Valores lidos uma vez, no arranque.
pub struct Opcoes {
    /// Porta pedida no arranque. Vale mais do que a das definições.
    pub porta: Option<u16>,
    pub fuso: UtcOffset,
}

pub static OPCOES: OnceLock<Opcoes> = OnceLock::new();

/// O CSS vai dentro do executável. A política impede que uma ligação num e-mail
/// faça a iframe navegar para fora da aplicação.
const CABECA: &str = concat!(
    r#"<meta http-equiv="Content-Security-Policy" content="frame-src 'none'"><style>"#,
    include_str!("../assets/tailwind.css"),
    "</style>"
);

fn main() {
    let porta = match ler_porta() {
        Ok(porta) => porta,
        Err(erro) => {
            eprintln!("{erro}");
            std::process::exit(2);
        }
    };
    if instancia::ja_aberta(porta) {
        println!("O Inboxide já está aberto. A janela dele passa para a frente.");
        return;
    }
    // Tem de ser lido antes de existirem outras threads.
    let fuso = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
    let _ = OPCOES.set(Opcoes { porta, fuso });

    let janela = WindowBuilder::new()
        .with_title("Inboxide")
        .with_inner_size(LogicalSize::new(1180.0, 760.0))
        .with_min_inner_size(LogicalSize::new(900.0, 520.0));
    let janela = com_icone(janela);
    dioxus::LaunchBuilder::desktop()
        .with_cfg(
            Config::new()
                .with_window(janela)
                .with_menu(None)
                // O módulo `bandeja` trata do clique no ícone.
                .with_tray_icon_show_window_on_click(false)
                .with_custom_head(CABECA.into()),
        )
        .launch(app::App);
}

/// O Dioxus tira o ícone da janela do executável. Falta o da barra de tarefas, que é maior.
#[cfg(windows)]
fn com_icone(janela: WindowBuilder) -> WindowBuilder {
    use dioxus::desktop::tao::{
        dpi::PhysicalSize,
        platform::windows::{IconExtWindows, WindowBuilderExtWindows},
        window::Icon,
    };
    janela.with_taskbar_icon(Icon::from_resource(32512, Some(PhysicalSize::new(64, 64))).ok())
}

#[cfg(not(windows))]
fn com_icone(janela: WindowBuilder) -> WindowBuilder {
    let icone = dioxus::desktop::icon_from_memory(include_bytes!("../icones/icone.png"));
    janela.with_window_icon(icone.ok())
}

/// `--porta N` tem prioridade sobre a variável INBOXIDE_PORT.
fn ler_porta() -> Result<Option<u16>, String> {
    let mut argumentos = std::env::args().skip(1);
    let valor = match argumentos.next().as_deref() {
        Some("--porta") => argumentos
            .next()
            .ok_or("Falta o número a seguir a --porta")?,
        Some(outro) => return Err(format!("Opção desconhecida: {outro}. Use --porta <número>")),
        None => match std::env::var("INBOXIDE_PORT") {
            Ok(valor) => valor,
            Err(_) => return Ok(None),
        },
    };
    validar_porta(&valor)
        .map(Some)
        .ok_or(format!("Porta inválida: {valor}"))
}
