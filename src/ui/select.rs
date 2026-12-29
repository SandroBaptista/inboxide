//! Alterado face ao rust/ui: o original abre e fecha com um script na página e mostra o valor em
//! vez do texto. Aqui o estado está em Rust, o valor vem de fora e há teclado (setas, Enter, Esc).
//! As classes são as originais.

use dioxus::{document::eval, prelude::*};
use tw_merge::tw_merge;

use crate::icons::{Icon, tabler};

#[derive(Clone, Copy)]
struct SelectContext {
    aberto: Signal<bool>,
    valor: Signal<String>,
    on_change: EventHandler<String>,
}

#[component]
pub fn Select(
    children: Element,
    #[props(into)] value: ReadSignal<String>,
    on_change: EventHandler<String>,
    #[props(into, optional)] class: Option<String>,
) -> Element {
    let mut aberto = use_signal(|| false);
    let mut valor = use_signal(|| value.peek().clone());
    use_effect(move || valor.set(value()));
    use_context_provider(|| SelectContext {
        aberto,
        valor,
        on_change,
    });
    let merged = tw_merge!("relative w-fit", class.as_deref().unwrap_or(""));
    rsx! {
        div {
            "data-name": "Select",
            class: "{merged}",
            onkeydown: move |e| {
                if !aberto() {
                    return;
                }
                match e.key() {
                    Key::Escape | Key::Tab => {
                        aberto.set(false);
                        eval("document.activeElement?.closest('[data-name=Select]')?.querySelector('button')?.focus()");
                    }
                    Key::ArrowDown => focar("nextElementSibling"),
                    Key::ArrowUp => focar("previousElementSibling"),
                    _ => return,
                }
                e.prevent_default();
            },
            if aberto() {
                // Apanha o clique fora da lista.
                div { class: "fixed inset-0 z-40", onclick: move |_| aberto.set(false) }
            }
            {children}
        }
    }
}

fn focar(vizinho: &str) {
    eval(&format!(
        "const a = document.activeElement; if (a?.role === 'option' && a.{vizinho}?.role === 'option') a.{vizinho}.focus()"
    ));
}

#[component]
pub fn SelectTrigger(
    children: Element,
    #[props(into, optional)] id: Option<String>,
    #[props(into, optional)] class: Option<String>,
) -> Element {
    let mut aberto = use_context::<SelectContext>().aberto;
    let merged = tw_merge!(
        "w-full p-2 h-9 inline-flex items-center justify-between text-sm font-medium whitespace-nowrap rounded-md transition-colors focus:outline-none focus:ring-1 focus:ring-ring focus-visible:outline-hidden focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 [&_svg:not(:last-child)]:mr-2 [&_svg:not(:first-child)]:ml-2 [&_svg:not([class*='size-'])]:size-4 border bg-background border-input hover:bg-accent hover:text-accent-foreground",
        class.as_deref().unwrap_or("")
    );
    rsx! {
        button {
            r#type: "button",
            id,
            class: "{merged}",
            "data-name": "SelectTrigger",
            "aria-haspopup": "listbox",
            "aria-expanded": aberto(),
            onclick: move |_| aberto.toggle(),
            {children}
            Icon { data: tabler::ChevronDown, class: "text-muted-foreground" }
        }
    }
}

#[component]
pub fn SelectValue(children: Element) -> Element {
    rsx! {
        span { "data-name": "SelectValue", class: "flex min-w-0 items-center text-sm", {children} }
    }
}

#[component]
pub fn SelectContent(children: Element, #[props(into, optional)] class: Option<String>) -> Element {
    if !(use_context::<SelectContext>().aberto)() {
        return rsx! {};
    }
    let merged = tw_merge!(
        "w-full overflow-auto z-50 p-1 rounded-md border bg-card shadow-md h-fit max-h-[300px] absolute top-[calc(100%+4px)] left-0",
        class.as_deref().unwrap_or("")
    );
    rsx! {
        div { "data-name": "SelectContent", role: "listbox", class: "{merged}",
            // Perto do fundo da janela, desliza a página até a lista caber.
            onmounted: move |_| {
                eval("document.querySelector('[data-name=SelectContent]')?.scrollIntoView({ block: 'nearest' })");
            },
            {children}
        }
    }
}

#[component]
pub fn SelectOption(
    children: Element,
    #[props(into)] value: String,
    #[props(into, optional)] class: Option<String>,
) -> Element {
    let SelectContext {
        mut aberto,
        mut valor,
        on_change,
    } = use_context();
    let escolhida = *valor.read() == value;
    let escolher = use_callback(move |value: String| {
        aberto.set(false);
        valor.set(value.clone());
        on_change.call(value);
    });
    let ao_teclar = value.clone();
    let merged = tw_merge!(
        "group inline-flex gap-2 items-center w-full rounded-sm px-2 py-1.5 text-sm cursor-pointer no-underline transition-colors duration-200 text-popover-foreground hover:bg-accent hover:text-accent-foreground [&_svg:not([class*='size-'])]:size-4",
        "outline-none focus:bg-accent focus:text-accent-foreground",
        class.as_deref().unwrap_or("")
    );
    rsx! {
        div {
            "data-name": "SelectOption",
            class: "{merged}",
            role: "option",
            tabindex: "0",
            "aria-selected": escolhida,
            onmounted: move |e| async move {
                if escolhida {
                    let _ = e.set_focus(true).await;
                }
            },
            onclick: move |_| escolher.call(value.clone()),
            onkeydown: move |e| {
                if e.key() == Key::Enter || e.key() == Key::Character(" ".into()) {
                    e.prevent_default();
                    escolher.call(ao_teclar.clone());
                }
            },
            span { class: "flex min-w-0 items-center gap-2", {children} }
            Icon { data: tabler::Check, class: "ml-auto opacity-0 size-4 text-muted-foreground group-aria-selected:opacity-100" }
        }
    }
}
