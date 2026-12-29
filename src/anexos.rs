use std::{rc::Rc, sync::Arc};

use base64::{Engine, prelude::BASE64_STANDARD};
use dioxus::prelude::*;
use dioxus_i18n::t;
use inboxide::{
    limites::TEXTO_VISIVEL,
    mensagem::{Anexo, Conteudo, Mensagem, Previa},
    pdf::{self, ErroPdf},
};

use crate::{
    app::{inicio, tamanho},
    icons::{Icon, IconData, tabler},
    preferencias::Preferencias,
    ui::{
        button::{Button, ButtonSize, ButtonVariant},
        empty::{Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant},
        item::{Item, ItemActions, ItemContent, ItemGroup, ItemMedia, ItemSize, ItemTitle},
    },
};

const ZOOM_MINIMO: usize = 50;
const ZOOM_MAXIMO: usize = 300;

/// Lista de anexos em cima, e o anexo escolhido por baixo.
#[component]
pub fn Anexos(msg: Rc<Mensagem>, aberto: Signal<usize>) -> Element {
    let idioma = use_context::<Preferencias>().valor.read().idioma;
    rsx! {
        div { class: "flex h-full flex-col",
            div { class: "max-h-40 shrink-0 overflow-y-auto border-b p-2",
                ItemGroup { class: "gap-1",
                    for (indice, anexo) in msg.anexos.iter().enumerate() {
                        Item { key: "{indice}", size: ItemSize::Xs, class: "flex-nowrap", atual: aberto() == indice, onclick: move |_| aberto.set(indice),
                            ItemMedia { class: "text-muted-foreground",
                                Icon { data: icone(anexo.previa()), class: "size-5" }
                            }
                            ItemContent { class: "min-w-0",
                                ItemTitle { class: "w-full font-normal",
                                    span { class: "truncate",
                                        if anexo.nome.is_empty() {
                                            {t!("sem-nome")}
                                        } else {
                                            "{anexo.nome}"
                                        }
                                    }
                                }
                            }
                            ItemActions { class: "shrink-0 text-xs text-muted-foreground", "{anexo.tipo}, {tamanho(anexo.tamanho, idioma)}" }
                        }
                    }
                }
            }
            // A chave repõe a página e o zoom em cada anexo.
            for (indice, anexo) in msg.anexos.iter().enumerate().filter(|(i, _)| *i == aberto()) {
                div { key: "{indice}", class: "min-h-0 flex-1", {previsualizar(anexo, idioma)} }
            }
        }
    }
}

fn icone(previa: Previa) -> IconData {
    match previa {
        Previa::Pdf => tabler::FileTypePdf,
        Previa::Imagem(_) => tabler::Photo,
        Previa::Texto => tabler::FileText,
        Previa::Nenhuma => tabler::File,
    }
}

fn previsualizar(anexo: &Anexo, idioma: inboxide::definicoes::Idioma) -> Element {
    match (anexo.previa(), &anexo.conteudo) {
        (Previa::Pdf, Conteudo::Binario(dados)) => rsx! { PreviaPdf { dados: dados.clone() } },
        (Previa::Imagem(tipo), Conteudo::Binario(dados)) => rsx! {
            PreviaImagem {
                endereco: format!("data:{tipo};base64,{}", BASE64_STANDARD.encode(dados.as_slice())),
                nome: anexo.nome.clone(),
            }
        },
        (Previa::Texto, _) => {
            let texto = anexo.texto();
            let (visivel, cortado) = inicio(&texto, TEXTO_VISIVEL);
            rsx! {
                div { class: "h-full overflow-auto",
                    if cortado {
                        p { class: "border-b bg-muted px-4 py-2 text-muted-foreground",
                            {t!("texto-cortado", tamanho: tamanho(TEXTO_VISIVEL, idioma))}
                        }
                    }
                    pre { class: "p-4 font-mono text-xs whitespace-pre-wrap break-words select-text", "{visivel}" }
                }
            }
        }
        _ => rsx! { Aviso { {t!("sem-previa")} } },
    }
}

#[component]
fn Aviso(children: Element) -> Element {
    rsx! {
        div { class: "flex h-full p-4", role: "status",
            Empty { class: "flex-1",
                EmptyHeader {
                    EmptyMedia { variant: EmptyMediaVariant::Icon, Icon { data: tabler::File } }
                    EmptyDescription { {children} }
                }
            }
        }
    }
}

#[component]
fn PreviaImagem(endereco: String, nome: String) -> Element {
    let mut falhou = use_signal(|| false);
    if falhou() {
        return rsx! { Aviso { {t!("imagem-invalida")} } };
    }
    rsx! {
        div { class: "flex h-full items-center justify-center bg-surface p-4",
            img {
                class: "max-h-full max-w-full object-contain",
                src: endereco,
                alt: nome,
                onerror: move |_| falhou.set(true),
            }
        }
    }
}

#[component]
fn PreviaPdf(dados: Arc<Vec<u8>>) -> Element {
    let mut pagina = use_signal(|| 0usize);
    let mut zoom = use_signal(|| 100usize);
    let desenho = use_resource(move || {
        let (dados, indice) = (dados.clone(), pagina());
        async move {
            // Noutra thread, para a janela continuar a responder. Um PDF estragado que faça a
            // biblioteca entrar em pânico chega aqui como erro.
            let pagina = tokio::task::spawn_blocking(move || pdf::desenhar(dados, indice))
                .await
                .unwrap_or(Err(ErroPdf::Invalido))?;
            let endereco = format!(
                "data:image/png;base64,{}",
                BASE64_STANDARD.encode(pagina.png)
            );
            Ok::<_, ErroPdf>((endereco, pagina.total))
        }
    });

    let desenho = desenho.read();
    let (endereco, total) = match &*desenho {
        None => return rsx! { Aviso { {t!("pdf-a-carregar")} } },
        Some(Err(ErroPdf::Protegido)) => return rsx! { Aviso { {t!("pdf-protegido")} } },
        Some(Err(ErroPdf::Invalido)) => return rsx! { Aviso { {t!("pdf-invalido")} } },
        Some(Ok((endereco, total))) => (endereco, *total),
    };
    let descricao = t!("pdf-pagina", pagina: pagina() + 1, total: total);
    rsx! {
        div { class: "flex h-full flex-col",
            div { class: "flex shrink-0 items-center gap-1 border-b px-2 py-1",
                BotaoDeIcone { icone: tabler::ChevronLeft, texto: t!("pagina-anterior"), disabled: pagina() == 0, onclick: move |_| pagina -= 1 }
                BotaoDeIcone { icone: tabler::ChevronRight, texto: t!("pagina-seguinte"), disabled: pagina() + 1 >= total, onclick: move |_| pagina += 1 }
                span { class: "px-2 text-muted-foreground tabular-nums", role: "status", "{descricao}" }
                div { class: "flex-1" }
                BotaoDeIcone { icone: tabler::ZoomOut, texto: t!("reduzir"), disabled: zoom() <= ZOOM_MINIMO, onclick: move |_| zoom -= 25 }
                span { class: "w-12 text-center text-muted-foreground tabular-nums", "{zoom}%" }
                BotaoDeIcone { icone: tabler::ZoomIn, texto: t!("ampliar"), disabled: zoom() >= ZOOM_MAXIMO, onclick: move |_| zoom += 25 }
            }
            div { class: "min-h-0 flex-1 overflow-auto bg-surface p-4",
                img { class: "mx-auto max-w-none border shadow-sm", style: "width: {zoom}%", src: "{endereco}", alt: "{descricao}" }
            }
        }
    }
}

#[component]
fn BotaoDeIcone(
    icone: IconData,
    texto: String,
    disabled: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        Button { variant: ButtonVariant::Ghost, size: ButtonSize::IconSm, title: texto.clone(), aria_label: texto, disabled, onclick,
            Icon { data: icone }
        }
    }
}
