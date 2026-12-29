use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
};

use dioxus::prelude::*;
use dioxus_i18n::t;
use inboxide::definicoes::{Cor, Idioma, LIMITES_DE_MENSAGENS, Tema, Tom, validar_porta};
use strum::VariantArray;

use crate::{
    bandeja,
    icons::{Icon, IconData, tabler},
    notificacoes,
    preferencias::{Preferencias, porta_forcada},
    ui::{
        alert::{Alert, AlertDescription, AlertVariant},
        button::{Button, ButtonVariant},
        card::{Card, CardContent, CardHeader, CardTitle},
        field::{
            Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldTitle,
            FieldVariant,
        },
        input::Input,
        select::{Select, SelectContent, SelectOption, SelectTrigger, SelectValue},
        switch::Switch,
    },
};

/// Cada escolha aplica-se e grava-se logo. Só a porta espera por "Aplicar".
#[component]
pub fn EcraDefinicoes(onporta: EventHandler<u16>, onmaximo: EventHandler<usize>) -> Element {
    let preferencias = use_context::<Preferencias>();
    let atuais = preferencias.valor.read().clone();
    let mut porta = use_signal(|| preferencias.valor.peek().porta.to_string());
    let mut falha = use_signal(|| None::<String>);
    let porta_valida = validar_porta(&porta.read());

    let mut limites = LIMITES_DE_MENSAGENS.to_vec();
    // Um valor escrito à mão no ficheiro também aparece na lista.
    if !limites.contains(&atuais.maximo_de_mensagens) {
        limites.push(atuais.maximo_de_mensagens);
        limites.sort_unstable();
    }

    rsx! {
        main { class: "min-h-0 flex-1 overflow-y-auto p-6",
            div { class: "mx-auto flex max-w-3xl flex-col gap-6",
                if let Some(erro) = preferencias.erro.read().clone() {
                    Alert { variant: AlertVariant::Destructive,
                        Icon { data: tabler::AlertTriangle, class: "size-4" }
                        AlertDescription { {t!("def-erro-guardar", erro: erro)} }
                    }
                }

                Card {
                    CardHeader { CardTitle { {t!("def-servidor")} } }
                    CardContent {
                        FieldGroup {
                            Field { variant: FieldVariant::Horizontal, invalid: porta_valida.is_none(),
                                FieldContent {
                                    FieldLabel { html_for: "porta", {t!("def-porta")} }
                                    if porta_valida.is_none() {
                                        FieldError { {t!("def-porta-invalida")} }
                                    } else {
                                        FieldDescription {
                                            match porta_forcada() {
                                                Some(porta) => t!("def-porta-forcada", porta: porta.to_string()),
                                                None => t!("def-porta-ajuda"),
                                            }
                                        }
                                    }
                                }
                                form {
                                    class: "flex w-60 gap-2",
                                    onsubmit: move |e| {
                                        e.prevent_default();
                                        if let Some(porta) = validar_porta(&porta.peek()) {
                                            onporta.call(porta);
                                        }
                                    },
                                    Input { id: "porta", class: "flex-1", value: porta.peek().clone(), oninput: move |e: FormEvent| porta.set(e.value()) }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        button_type: "submit",
                                        disabled: porta_valida.is_none_or(|p| p == atuais.porta),
                                        {t!("def-aplicar")}
                                    }
                                }
                            }
                            Escolha {
                                id: "maximo",
                                titulo: t!("def-maximo"),
                                ajuda: t!("def-maximo-ajuda"),
                                opcoes: limites.iter().map(ToString::to_string).collect::<Vec<_>>(),
                                atual: limites.iter().position(|l| *l == atuais.maximo_de_mensagens).unwrap_or_default(),
                                onescolher: move |indice: usize| onmaximo.call(limites[indice]),
                            }
                            if bandeja::DISPONIVEL {
                                Field { variant: FieldVariant::Horizontal,
                                    FieldContent {
                                        FieldLabel { html_for: "bandeja", {t!("def-bandeja")} }
                                        FieldDescription { {t!("def-bandeja-ajuda")} }
                                    }
                                    Switch {
                                        id: "bandeja",
                                        checked: atuais.bandeja,
                                        onchange: move |ligado| preferencias.alterar(|d| d.bandeja = ligado),
                                    }
                                }
                            }
                        }
                    }
                }

                Card {
                    CardHeader { CardTitle { {t!("def-aparencia")} } }
                    CardContent {
                        FieldGroup {
                            Escolha {
                                id: "idioma",
                                titulo: t!("def-idioma"),
                                opcoes: vec!["Português".to_owned(), "English".to_owned()],
                                atual: match atuais.idioma {
                                    Idioma::Portugues => 0,
                                    Idioma::Ingles => 1,
                                },
                                onescolher: move |indice| {
                                    preferencias.alterar(|d| d.idioma = [Idioma::Portugues, Idioma::Ingles][indice]);
                                },
                            }
                            Escolha {
                                id: "tema",
                                titulo: t!("def-tema"),
                                icones: vec![tabler::DeviceDesktop, tabler::Sun, tabler::Moon],
                                opcoes: vec![t!("tema-sistema"), t!("tema-claro"), t!("tema-escuro")],
                                atual: match atuais.tema {
                                    Tema::Sistema => 0,
                                    Tema::Claro => 1,
                                    Tema::Escuro => 2,
                                },
                                onescolher: move |indice| {
                                    preferencias.alterar(|d| d.tema = [Tema::Sistema, Tema::Claro, Tema::Escuro][indice]);
                                },
                            }
                            Escolha {
                                id: "cor",
                                titulo: t!("def-cor"),
                                ajuda: t!("def-cor-ajuda"),
                                amostras: Cor::VARIANTS.iter().map(|c| Amostra::Cor(*c)).collect::<Vec<_>>(),
                                opcoes: Cor::VARIANTS
                                    .iter()
                                    .map(|c| match c {
                                        Cor::Nenhuma => t!("def-cor-nenhuma"),
                                        cor => format!("{cor:?}"),
                                    })
                                    .collect::<Vec<_>>(),
                                atual: Cor::VARIANTS.iter().position(|c| *c == atuais.cor).unwrap_or_default(),
                                onescolher: move |indice: usize| preferencias.alterar(|d| d.cor = Cor::VARIANTS[indice]),
                            }
                            Escolha {
                                id: "tom",
                                titulo: t!("def-tom"),
                                ajuda: t!("def-tom-ajuda"),
                                amostras: Tom::VARIANTS.iter().map(|t| Amostra::Tom(*t)).collect::<Vec<_>>(),
                                opcoes: Tom::VARIANTS.iter().map(|t| format!("{t:?}")).collect::<Vec<_>>(),
                                atual: Tom::VARIANTS.iter().position(|t| *t == atuais.tom).unwrap_or_default(),
                                onescolher: move |indice: usize| preferencias.alterar(|d| d.tom = Tom::VARIANTS[indice]),
                            }
                        }
                    }
                }

                if notificacoes::DISPONIVEIS {
                    Card {
                        CardHeader { CardTitle { {t!("def-notificacoes")} } }
                        CardContent {
                            FieldGroup {
                                Field { variant: FieldVariant::Horizontal,
                                    FieldContent {
                                        FieldLabel { html_for: "notificacoes", {t!("def-notificar")} }
                                        FieldDescription { {t!("def-notificar-ajuda")} }
                                    }
                                    Switch {
                                        id: "notificacoes",
                                        checked: atuais.notificacoes,
                                        onchange: move |ligado| preferencias.alterar(|d| d.notificacoes = ligado),
                                    }
                                }
                                Field { variant: FieldVariant::Horizontal,
                                    FieldContent {
                                        FieldLabel { html_for: "experimentar", {t!("def-experimentar")} }
                                        if let Some(erro) = falha() {
                                            FieldError { {t!("def-experimentar-erro", erro: erro)} }
                                        } else {
                                            FieldDescription { {t!("def-experimentar-ajuda")} }
                                        }
                                    }
                                    Button {
                                        id: "experimentar",
                                        variant: ButtonVariant::Outline,
                                        onclick: move |_| async move { falha.set(notificacoes::experimentar().await.err()) },
                                        Icon { data: tabler::Bell }
                                        {t!("def-experimentar-botao")}
                                    }
                                }
                            }
                        }
                    }
                }

                Card {
                    CardHeader { CardTitle { {t!("def-privacidade")} } }
                    CardContent {
                        Field { variant: FieldVariant::Horizontal,
                            FieldContent {
                                FieldLabel { html_for: "remoto", {t!("def-remoto")} }
                                FieldDescription { {t!("def-remoto-ajuda")} }
                            }
                            Switch {
                                id: "remoto",
                                checked: atuais.conteudo_remoto,
                                onchange: move |ligado| preferencias.alterar(|d| d.conteudo_remoto = ligado),
                            }
                        }
                    }
                }

                Sobre {}
            }
        }
    }
}

#[component]
fn Sobre() -> Element {
    let licencas = use_hook(licencas_de_terceiros);
    let mut falha = use_signal(|| None::<String>);

    rsx! {
        Card {
            CardHeader { CardTitle { {t!("def-sobre")} } }
            CardContent {
                FieldGroup {
                    FieldContent {
                        FieldTitle { "Inboxide" }
                        FieldDescription { {t!("def-versao", versao: env!("CARGO_PKG_VERSION"))} }
                    }
                    FieldContent {
                        FieldTitle { {t!("def-creditos")} }
                        // O Dioxus abre ligações externas no browser do sistema.
                        FieldDescription {
                            a { href: "https://github.com/rust-ui/ui", "rust/ui" }
                            " · "
                            a { href: "https://github.com/tabler/tabler-icons", "Tabler Icons" }
                        }
                    }
                    Field { variant: FieldVariant::Horizontal,
                        FieldContent {
                            FieldTitle { {t!("def-licencas")} }
                            if let Some(erro) = falha() {
                                FieldError { {t!("def-licencas-erro", erro: erro)} }
                            } else if licencas.is_some() {
                                FieldDescription { {t!("def-licencas-ajuda")} }
                            } else {
                                FieldDescription { {t!("def-licencas-sem-ficheiro")} }
                            }
                        }
                        if let Some(ficheiro) = licencas {
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: move |_| falha.set(abrir_no_sistema(&ficheiro).err().map(|e| e.to_string())),
                                Icon { data: tabler::ExternalLink }
                                {t!("def-licencas-botao")}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// O instalador e o portable trazem este ficheiro ao lado do executável. Com `cargo run`, não existe.
fn licencas_de_terceiros() -> Option<PathBuf> {
    let ficheiro = std::env::current_exe()
        .ok()?
        .with_file_name("THIRD-PARTY-LICENSES.html");
    ficheiro.is_file().then_some(ficheiro)
}

fn abrir_no_sistema(ficheiro: &Path) -> io::Result<()> {
    let programa = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    Command::new(programa).arg(ficheiro).spawn().map(drop)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Amostra {
    Cor(Cor),
    Tom(Tom),
}

#[component]
fn Bola(amostra: Amostra) -> Element {
    let (cor, tom) = match amostra {
        Amostra::Cor(cor) => (Some(<&str>::from(cor)), None),
        Amostra::Tom(tom) => (None, Some(<&str>::from(tom))),
    };
    rsx! {
        span { class: "size-3.5 shrink-0 rounded-full bg-(--amostra)", "data-cor": cor, "data-tom": tom, aria_hidden: "true" }
    }
}

/// Campo com uma lista de opções, identificadas pela posição.
#[component]
pub fn Escolha(
    id: &'static str,
    titulo: String,
    #[props(into, optional)] ajuda: Option<String>,
    opcoes: Vec<String>,
    /// Um por opção, pela mesma ordem. Vazio quando as opções não têm ícone.
    #[props(default)]
    icones: Vec<IconData>,
    /// Bolas de cor, também uma por opção.
    #[props(default)]
    amostras: Vec<Amostra>,
    atual: usize,
    onescolher: EventHandler<usize>,
) -> Element {
    rsx! {
        Field { variant: FieldVariant::Horizontal,
            FieldContent {
                FieldLabel { html_for: id, "{titulo}" }
                if let Some(ajuda) = ajuda {
                    FieldDescription { "{ajuda}" }
                }
            }
            Select {
                class: "w-60 shrink-0",
                value: atual.to_string(),
                on_change: move |valor: String| {
                    if let Ok(indice) = valor.parse() {
                        onescolher.call(indice);
                    }
                },
                SelectTrigger { id, SelectValue {
                        if let Some(amostra) = amostras.get(atual) {
                            span { class: "mr-2 flex", Bola { amostra: *amostra } }
                        }
                        if let Some(icone) = icones.get(atual) {
                            Icon { data: *icone }
                        }
                        span { class: "truncate", "{opcoes[atual]}" }
                    } }
                SelectContent {
                    for (indice, texto) in opcoes.iter().enumerate() {
                        SelectOption { key: "{indice}", value: indice.to_string(),
                            if let Some(amostra) = amostras.get(indice) {
                                Bola { amostra: *amostra }
                            }
                            if let Some(icone) = icones.get(indice) {
                                Icon { data: *icone, class: "size-4 shrink-0" }
                            }
                            span { class: "truncate", "{texto}" }
                        }
                    }
                }
            }
        }
    }
}
