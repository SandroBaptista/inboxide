//! Textos da janela em Fluent, um ficheiro por idioma em `idiomas/`.

use dioxus_i18n::{
    fluent::{FluentBundle, FluentResource},
    unic_langid::langid,
};

use crate::definicoes::Idioma;

pub const PORTUGUES: &str = include_str!("../idiomas/pt-PT.ftl");
pub const INGLES: &str = include_str!("../idiomas/en.ftl");

pub fn textos(idioma: Idioma) -> FluentBundle<FluentResource> {
    let (id, fonte) = match idioma {
        Idioma::Portugues => (langid!("pt-PT"), PORTUGUES),
        Idioma::Ingles => (langid!("en"), INGLES),
    };
    let mut textos = FluentBundle::new(vec![id]);
    // Sem isto, o Fluent rodeia cada valor com caracteres invisíveis, que iriam na cópia
    // de "127.0.0.1:1025".
    textos.set_use_isolating(false);
    let recurso = FluentResource::try_new(fonte.to_owned()).unwrap_or_else(|(recurso, _)| recurso);
    textos.add_resource_overriding(recurso);
    textos
}
