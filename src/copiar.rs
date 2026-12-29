use std::{
    sync::{LazyLock, Mutex},
    time::Duration,
};

use arboard::Clipboard;
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    icons::{Icon, tabler},
    ui::button::{Button, ButtonSize, ButtonVariant},
};

// Fica aberta: em Linux, o texto copiado perde-se quando o objeto é destruído.
static AREA: LazyLock<Mutex<Option<Clipboard>>> = LazyLock::new(|| Mutex::new(None));

/// Usa a área de transferência do sistema. A do browser exige uma origem segura, e a página
/// da aplicação em Windows é `http://`.
fn copiar(texto: String) -> Result<(), arboard::Error> {
    let mut area = AREA.lock().unwrap_or_else(|e| e.into_inner());
    let area = match &mut *area {
        Some(area) => area,
        vazia => vazia.insert(Clipboard::new()?),
    };
    area.set_text(texto)
}

/// Botão com ícone que confirma a cópia durante um momento.
#[component]
pub fn BotaoCopiar(texto: String, #[props(into, optional)] class: Option<String>) -> Element {
    let mut copiado = use_signal(|| false);
    let titulo = if copiado() {
        t!("copiado")
    } else {
        t!("copiar")
    };
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class,
            title: titulo.clone(),
            aria_label: titulo,
            onclick: move |_| {
                let texto = texto.clone();
                async move {
                    if copiar(texto).is_ok() {
                        copiado.set(true);
                        tokio::time::sleep(Duration::from_millis(1500)).await;
                        copiado.set(false);
                    }
                }
            },
            Icon { data: if copiado() { tabler::Check } else { tabler::Copy } }
        }
    }
}
