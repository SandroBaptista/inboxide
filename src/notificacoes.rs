//! Notificações do sistema quando chega um e-mail. Só existem em Windows.

use dioxus::prelude::*;
use dioxus_i18n::t;
use inboxide::limites::{ESPERA_DAS_NOTIFICACOES, TEXTO_DA_NOTIFICACAO};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::{bandeja::mostrar_janela, preferencias::Preferencias};

pub const DISPONIVEIS: bool = cfg!(windows);

/// Mensagem que acabou de chegar.
pub struct Aviso {
    pub id: u64,
    pub de: String,
    pub assunto: String,
}

/// Devolve o canal por onde entram os avisos. `onabrir` recebe a mensagem da notificação clicada.
pub fn usar_notificacoes(
    preferencias: Preferencias,
    mut onabrir: impl FnMut(u64) + 'static,
) -> UnboundedSender<Aviso> {
    use_hook(move || {
        let (entrada, mut avisos) = unbounded_channel::<Aviso>();
        let (clique, mut cliques) = unbounded_channel::<u64>();
        spawn(async move {
            while let Some(primeiro) = avisos.recv().await {
                // Com a janela à frente, a lista já mostra a mensagem.
                if !preferencias.valor.peek().notificacoes || sistema::janela_a_frente() {
                    continue;
                }
                // Um envio em série dá uma só notificação.
                tokio::time::sleep(ESPERA_DAS_NOTIFICACOES).await;
                let mut total = 1;
                let mut ultimo = primeiro;
                while let Ok(aviso) = avisos.try_recv() {
                    total += 1;
                    ultimo = aviso;
                }
                let titulo = if total == 1 {
                    ultimo.de
                } else {
                    t!("notif-varias", total: total)
                };
                // Sem notificação, a mensagem continua na lista: a falha não interrompe nada.
                let _ = mostrar(titulo, ultimo.assunto, Some((ultimo.id, clique.clone()))).await;
            }
        });
        spawn(async move {
            while let Some(id) = cliques.recv().await {
                mostrar_janela();
                onabrir(id);
            }
        });
        entrada
    })
}

/// Mostra uma notificação de exemplo, mesmo com a janela à frente.
pub async fn experimentar() -> Result<(), String> {
    mostrar(t!("notif-exemplo"), t!("notif-exemplo-texto"), None).await
}

async fn mostrar(
    titulo: String,
    texto: String,
    clique: Option<(u64, UnboundedSender<u64>)>,
) -> Result<(), String> {
    let (titulo, texto) = (limpar(&titulo), limpar(&texto));
    tokio::task::spawn_blocking(move || sistema::mostrar(&titulo, &texto, clique))
        .await
        .map_err(|erro| erro.to_string())?
}

/// O texto vem do e-mail: sem caracteres de controlo, que o XML recusa, e com tamanho limitado.
fn limpar(texto: &str) -> String {
    let mut limpo: String = texto
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !matches!(c, '\u{fffe}' | '\u{ffff}'))
        .take(TEXTO_DA_NOTIFICACAO + 1)
        .collect();
    if limpo.chars().count() > TEXTO_DA_NOTIFICACAO {
        limpo.pop();
        limpo.push('…');
    }
    limpo
}

#[cfg(windows)]
mod sistema {
    use std::{fs, sync::OnceLock};

    use dioxus::desktop::{tao::platform::windows::WindowExtWindows, window};
    use tauri_winrt_notification::Toast;
    use tokio::sync::mpsc::UnboundedSender;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    const IDENTIFICADOR: &str = "Inboxide";

    /// O `is_focused` do tao não serve: o foco está no WebView2, que é uma janela filha.
    pub fn janela_a_frente() -> bool {
        // SAFETY: a função não recebe argumentos e só devolve um identificador.
        let a_frente = unsafe { GetForegroundWindow() };
        a_frente as isize == window().hwnd()
    }

    pub fn mostrar(
        titulo: &str,
        texto: &str,
        clique: Option<(u64, UnboundedSender<u64>)>,
    ) -> Result<(), String> {
        static REGISTO: OnceLock<Result<(), String>> = OnceLock::new();
        REGISTO.get_or_init(registar).clone()?;

        let mut notificacao = Toast::new(IDENTIFICADOR).title(titulo).text1(texto);
        if let Some((id, canal)) = clique {
            notificacao = notificacao.on_activated(move |_| {
                let _ = canal.send(id);
                Ok(())
            });
        }
        notificacao.show().map_err(|erro| erro.to_string())
    }

    /// O Windows só aceita notificações de aplicações que conhece. Dá-lhe o nome e o ícone.
    fn registar() -> Result<(), String> {
        let chave = windows_registry::CURRENT_USER
            .create(format!(r"Software\Classes\AppUserModelId\{IDENTIFICADOR}"))
            .map_err(|erro| erro.to_string())?;
        chave
            .set_string("DisplayName", "Inboxide")
            .map_err(|erro| erro.to_string())?;
        // Sem ícone, a notificação aparece na mesma.
        if let Some(pasta) = dirs::data_local_dir().map(|p| p.join("inboxide")) {
            let icone = pasta.join("icone.png");
            let escrito = fs::create_dir_all(&pasta)
                .and_then(|()| fs::write(&icone, include_bytes!("../icones/icone.png")));
            if escrito.is_ok() {
                let _ = chave.set_string("IconUri", icone.to_string_lossy());
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod sistema {
    use tokio::sync::mpsc::UnboundedSender;

    pub fn janela_a_frente() -> bool {
        true
    }

    pub fn mostrar(
        _titulo: &str,
        _texto: &str,
        _clique: Option<(u64, UnboundedSender<u64>)>,
    ) -> Result<(), String> {
        Err("Só disponível em Windows".to_owned())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limpa_o_texto_do_email() {
        assert_eq!(limpar("Olá\u{1} <Ana> ✓\r\n"), "Olá  <Ana> ✓  ");
        let longo = limpar(&"ã".repeat(5_000));
        assert_eq!(longo.chars().count(), TEXTO_DA_NOTIFICACAO + 1);
        assert!(longo.ends_with('…'));
        assert_eq!(
            limpar(&"a".repeat(TEXTO_DA_NOTIFICACAO)).len(),
            TEXTO_DA_NOTIFICACAO
        );
    }
}
