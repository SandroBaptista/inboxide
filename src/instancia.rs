//! Uma só aplicação aberta por porta. Com a janela na bandeja, abrir de novo pelo atalho mostra a
//! que já existe, em vez de dar um erro de porta ocupada. Só em Windows.

pub use sistema::{ja_aberta, usar_instancia};

#[cfg(windows)]
mod sistema {
    use std::{ptr, sync::OnceLock, thread};

    use dioxus::prelude::*;
    use tokio::sync::mpsc::unbounded_channel;
    use windows_sys::Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0},
        System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
        UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
    };

    use crate::bandeja::mostrar_janela;

    /// Evento do Windows com que uma segunda aplicação pede à primeira para mostrar a janela.
    static PEDIDO: OnceLock<isize> = OnceLock::new();

    /// Se já houver uma aplicação aberta, pede-lhe para mostrar a janela e devolve `true`.
    /// Uma porta indicada no arranque conta como outra aplicação.
    pub fn ja_aberta(porta: Option<u16>) -> bool {
        let nome = match porta {
            Some(porta) => format!(r"Local\Inboxide-{porta}"),
            None => r"Local\Inboxide".to_owned(),
        };
        let nome: Vec<u16> = nome.encode_utf16().chain([0]).collect();
        // SAFETY: o nome termina em zero e existe até ao fim da chamada.
        let (evento, erro) = unsafe {
            (
                CreateEventW(ptr::null(), 0, 0, nome.as_ptr()),
                GetLastError(),
            )
        };
        if evento.is_null() {
            return false;
        }
        if erro != ERROR_ALREADY_EXISTS {
            let _ = PEDIDO.set(evento as isize);
            return false;
        }
        // SAFETY: o evento é válido até este processo terminar. O Windows só deixa a outra
        // aplicação passar para a frente se esta, que a pessoa acabou de abrir, o permitir.
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
            SetEvent(evento) != 0
        }
    }

    pub fn usar_instancia() {
        use_hook(|| {
            let Some(&evento) = PEDIDO.get() else { return };
            let (entrada, mut pedidos) = unbounded_channel();
            thread::spawn(move || {
                // SAFETY: o evento nunca é fechado enquanto a aplicação corre.
                while unsafe { WaitForSingleObject(evento as HANDLE, INFINITE) } == WAIT_OBJECT_0
                    && entrada.send(()).is_ok()
                {}
            });
            spawn(async move {
                while pedidos.recv().await.is_some() {
                    mostrar_janela();
                }
            });
        });
    }
}

#[cfg(not(windows))]
mod sistema {
    pub fn ja_aberta(_porta: Option<u16>) -> bool {
        false
    }

    pub fn usar_instancia() {}
}
