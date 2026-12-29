//! Liga as definições guardadas em disco à janela.

use dioxus::prelude::*;
use dioxus_i18n::prelude::{I18nBundle, use_init_i18n_from_bundle};
use inboxide::{definicoes::Definicoes, traducoes::textos};

use crate::OPCOES;

#[derive(Clone, Copy, PartialEq)]
pub struct Preferencias {
    pub valor: Signal<Definicoes>,
    /// Última falha ao gravar o ficheiro.
    pub erro: Signal<Option<String>>,
}

pub fn usar_preferencias() -> Preferencias {
    let preferencias = use_context_provider(|| Preferencias {
        valor: Signal::new(Definicoes::abrir()),
        erro: Signal::new(None),
    });
    use_init_i18n_from_bundle(|| textos(preferencias.valor.peek().idioma));
    preferencias
}

impl Preferencias {
    /// Porta em uso: a do arranque, se existir, ou a guardada.
    pub fn porta(&self) -> u16 {
        porta_forcada().unwrap_or(self.valor.read().porta)
    }

    /// Aplica a alteração já, e grava-a.
    pub fn alterar(mut self, mudar: impl FnOnce(&mut Definicoes)) {
        let antes = self.valor.peek().idioma;
        mudar(&mut self.valor.write());
        let agora = self.valor.peek().clone();
        if agora.idioma != antes {
            consume_context::<I18nBundle>().set_bundle(textos(agora.idioma));
        }
        let gravacao = Definicoes::caminho().map_or(Ok(()), |c| agora.guardar(&c));
        self.erro.set(gravacao.err().map(|e| e.to_string()));
    }
}

pub fn porta_forcada() -> Option<u16> {
    OPCOES.get().and_then(|o| o.porta)
}
