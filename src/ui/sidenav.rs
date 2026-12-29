//! Alterado face ao rust/ui:
//! - `data-collapsible` é preenchido, para o modo `Icon` recolher até aos ícones;
//! - a barra ocupa a altura do `SidenavWrapper` e não a da janela, por causa da barra de estado;
//! - `SidenavWrapper` avisa quando abre ou fecha, para a escolha ficar gravada;
//! - `SidenavMenuButton` aceita `onclick`, `title` e `aria_label`;
//! - saíram os componentes que esta aplicação não usa.

use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy)]
pub struct SidenavContext {
    pub open: Signal<bool>,
    onchange: Option<EventHandler<bool>>,
}

impl SidenavContext {
    pub fn toggle(mut self) {
        let aberta = !(self.open)();
        self.open.set(aberta);
        if let Some(onchange) = self.onchange {
            onchange.call(aberta);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, strum::IntoStaticStr)]
pub enum SidenavVariant {
    #[default]
    Sidenav,
    Floating,
    Inset,
}

impl SidenavVariant {
    fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, strum::IntoStaticStr)]
pub enum SidenavSide {
    #[default]
    Left,
    Right,
}

impl SidenavSide {
    fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, strum::IntoStaticStr)]
pub enum SidenavCollapsible {
    #[default]
    Offcanvas,
    None,
    Icon,
}

impl SidenavCollapsible {
    #[allow(dead_code)]
    fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, strum::IntoStaticStr)]
pub enum SidenavState {
    #[default]
    Expanded,
    Collapsed,
}

impl SidenavState {
    fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SidenavMenuButtonVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SidenavMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

#[component]
pub fn SidenavInset(
    #[props(into, optional)] class: Option<String>,
    #[props(into, optional)] data_variant: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!(
        "bg-background relative flex w-full flex-1 flex-col data-[variant=Inset]:rounded-lg data-[variant=Inset]:border data-[variant=Inset]:border-sidenav-border data-[variant=Inset]:shadow-sm data-[variant=Inset]:m-2",
        class.as_deref().unwrap_or("")
    );
    rsx! { div { "data-name": "SidenavInset", "data-variant": data_variant, class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavInner(
    #[props(into, optional)] variant: Option<String>,
    #[props(into, optional)] class: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!(
        "flex flex-col w-full h-full bg-sidenav data-[variant=Floating]:rounded-lg data-[variant=Floating]:border data-[variant=Floating]:border-sidenav-border data-[variant=Floating]:shadow-sm",
        class.as_deref().unwrap_or("")
    );
    rsx! { div { "data-name": "SidenavInner", "data-variant": variant.as_deref().unwrap_or(""), class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavHeader(#[props(into, optional)] class: Option<String>, children: Element) -> Element {
    let merged_class = tw_merge!("flex flex-col gap-2 p-2", class.as_deref().unwrap_or(""));
    rsx! { div { "data-name": "SidenavHeader", class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavMenu(#[props(into, optional)] class: Option<String>, children: Element) -> Element {
    let merged_class = tw_merge!(
        "flex flex-col gap-1 w-full min-w-0",
        class.as_deref().unwrap_or("")
    );
    rsx! { ul { "data-name": "SidenavMenu", class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavMenuItem(
    #[props(into, optional)] class: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!("relative group/menu-item", class.as_deref().unwrap_or(""));
    rsx! { li { "data-name": "SidenavMenuItem", class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavContent(
    #[props(into, optional)] class: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!(
        "scrollbar__on_hover flex min-h-0 flex-1 flex-col gap-2 overflow-auto group-data-[collapsible=Icon]:overflow-hidden",
        class.as_deref().unwrap_or("")
    );
    rsx! { div { "data-name": "SidenavContent", class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavGroup(
    #[props(into, optional)] class: Option<String>,
    #[props(into, optional)] data_sidenav: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!(
        "flex relative flex-col p-2 w-full min-w-0",
        class.as_deref().unwrap_or("")
    );
    rsx! { div { "data-name": "SidenavGroup", "data-sidenav": data_sidenav, class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavGroupContent(
    #[props(into, optional)] class: Option<String>,
    #[props(into, optional)] data_sidenav: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!("w-full text-sm", class.as_deref().unwrap_or(""));
    rsx! { div { "data-name": "SidenavGroupContent", "data-sidenav": data_sidenav, class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavGroupLabel(
    #[props(into, optional)] class: Option<String>,
    children: Element,
) -> Element {
    let merged_class = tw_merge!(
        "text-sidenav-foreground/70 ring-sidenav-ring flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-medium outline-hidden transition-[margin,opacity] duration-200 ease-linear focus-visible:ring-2 [&>svg]:size-4 [&>svg]:shrink-0 group-data-[collapsible=Icon]:-mt-8 group-data-[collapsible=Icon]:opacity-0",
        class.as_deref().unwrap_or("")
    );
    rsx! { div { "data-name": "SidenavGroupLabel", class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavFooter(#[props(into, optional)] class: Option<String>, children: Element) -> Element {
    let merged_class = tw_merge!("flex flex-col gap-2 p-2", class.as_deref().unwrap_or(""));
    rsx! { footer { "data-name": "SidenavFooter", class: "{merged_class}", {children} } }
}

#[component]
pub fn SidenavWrapper(
    #[props(into, optional)] class: Option<String>,
    #[props(into, optional)] style: Option<String>,
    #[props(default = true)] default_open: bool,
    #[props(optional)] onchange: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let open = use_signal(|| default_open);
    provide_context(SidenavContext { open, onchange });
    let merged_class = tw_merge!(
        "group/sidenav-wrapper has-data-[variant=Inset]:bg-sidenav relative flex h-full w-full",
        class.as_deref().unwrap_or("")
    );
    let wrapper_style = format!(
        "--sidenav-width: 13rem; --sidenav-width-icon: 3rem;{}",
        style.as_deref().unwrap_or("")
    );
    rsx! {
        div {
            "data-name": "SidenavWrapper",
            style: "{wrapper_style}",
            class: "{merged_class}",
            {children}
        }
    }
}

#[component]
pub fn SidenavMenuButton(
    #[props(into, optional)] href: Option<String>,
    #[props(into, optional)] class: Option<String>,
    #[props(default = SidenavMenuButtonVariant::default())] variant: SidenavMenuButtonVariant,
    #[props(default = SidenavMenuButtonSize::default())] size: SidenavMenuButtonSize,
    #[props(into, optional)] aria_current: Option<String>,
    #[props(into, optional)] aria_label: Option<String>,
    #[props(into, optional)] title: Option<String>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let base = "peer/menu-button flex w-full items-center gap-2 overflow-hidden rounded-md p-2 text-left text-sm outline-hidden ring-sidenav-ring transition-[width,height,padding] hover:bg-sidenav-accent hover:text-sidenav-accent-foreground focus-visible:ring-2 active:bg-sidenav-accent active:text-sidenav-accent-foreground disabled:pointer-events-none disabled:opacity-50 group-has-data-[sidenav=menu-action]/menu-item:pr-8 aria-disabled:pointer-events-none aria-disabled:opacity-50 aria-[current=page]:bg-sidenav-accent aria-[current=page]:font-medium aria-[current=page]:text-sidenav-accent-foreground data-[state=open]:hover:bg-sidenav-accent data-[state=open]:hover:text-sidenav-accent-foreground [&>span:last-child]:truncate [&>svg]:size-4 [&>svg]:shrink-0 group-data-[collapsible=Icon]:size-8! group-data-[collapsible=Icon]:p-0! [&>svg]:stroke-2 aria-[current=page]:[&>svg]:stroke-[2.7]";
    let variant_class = match variant {
        SidenavMenuButtonVariant::Default => {
            "hover:bg-sidenav-accent hover:text-sidenav-accent-foreground"
        }
        SidenavMenuButtonVariant::Outline => {
            "bg-background shadow-[0_0_0_1px_hsl(var(--sidenav-border))] hover:bg-sidenav-accent hover:text-sidenav-accent-foreground hover:shadow-[0_0_0_1px_hsl(var(--sidenav-accent))]"
        }
    };
    let size_class = match size {
        SidenavMenuButtonSize::Default => "h-8 text-sm",
        SidenavMenuButtonSize::Sm => "h-7 text-xs",
        SidenavMenuButtonSize::Lg => "h-12",
    };
    let merged_class = tw_merge!(
        base,
        variant_class,
        size_class,
        class.as_deref().unwrap_or("")
    );

    if let Some(href) = href {
        rsx! {
            a {
                "data-name": "SidenavMenuButton",
                "data-variant": match variant {
                    SidenavMenuButtonVariant::Default => "Default",
                    SidenavMenuButtonVariant::Outline => "Outline",
                },
                "data-size": match size {
                    SidenavMenuButtonSize::Default => "default",
                    SidenavMenuButtonSize::Sm => "sm",
                    SidenavMenuButtonSize::Lg => "lg",
                },
                class: "{merged_class}",
                href: "{href}",
                "aria-current": aria_current.unwrap_or_else(|| "false".to_string()),
                {children}
            }
        }
    } else {
        rsx! {
            button {
                "data-name": "SidenavMenuButton",
                "data-variant": match variant {
                    SidenavMenuButtonVariant::Default => "Default",
                    SidenavMenuButtonVariant::Outline => "Outline",
                },
                "data-size": match size {
                    SidenavMenuButtonSize::Default => "default",
                    SidenavMenuButtonSize::Sm => "sm",
                    SidenavMenuButtonSize::Lg => "lg",
                },
                class: "{merged_class}",
                r#type: "button",
                title,
                "aria-label": aria_label,
                "aria-current": aria_current,
                onclick: move |e| {
                    if let Some(handler) = &onclick {
                        handler.call(e);
                    }
                },
                {children}
            }
        }
    }
}

#[component]
pub fn Sidenav(
    #[props(into, optional)] class: Option<String>,
    #[props(default = SidenavVariant::default())] variant: SidenavVariant,
    #[props(default = SidenavState::default())] data_state: SidenavState,
    #[props(default = SidenavSide::default())] data_side: SidenavSide,
    #[props(default = SidenavCollapsible::default())] data_collapsible: SidenavCollapsible,
    children: Element,
) -> Element {
    let is_open = use_context::<SidenavContext>().open;
    let class_value = class.as_deref().unwrap_or("").to_string();

    if data_collapsible == SidenavCollapsible::None {
        let merged = tw_merge!(
            "flex flex-col h-full bg-sidenav text-sidenav-foreground w-(--sidenav-width)",
            class_value
        );
        rsx! {
            aside {
                "data-name": "Sidenav",
                class: "{merged}",
                {children}
            }
        }
    } else {
        let gap_class = tw_merge!(
            "relative w-(--sidenav-width) bg-transparent transition-[width] duration-200 ease-linear group-data-[collapsible=Offcanvas]:w-0 group-data-[side=Right]:rotate-180",
            match variant {
                SidenavVariant::Sidenav => "group-data-[collapsible=Icon]:w-(--sidenav-width-icon)",
                SidenavVariant::Floating | SidenavVariant::Inset => {
                    "group-data-[collapsible=Icon]:w-[calc(var(--sidenav-width-icon)+(--spacing(4)))]"
                }
            }
        );
        let container_class = tw_merge!(
            "absolute inset-y-0 z-10 hidden h-full w-(--sidenav-width) transition-[left,right,width] duration-200 ease-linear md:flex",
            class_value,
            match data_side {
                SidenavSide::Left =>
                    "left-0 group-data-[collapsible=Offcanvas]:left-[calc(var(--sidenav-width)*-1)]",
                SidenavSide::Right =>
                    "right-0 group-data-[collapsible=Offcanvas]:right-[calc(var(--sidenav-width)*-1)]",
            },
            match variant {
                SidenavVariant::Sidenav =>
                    "group-data-[collapsible=Icon]:w-(--sidenav-width-icon) group-data-[side=Left]:border-r group-data-[side=Right]:border-l",
                SidenavVariant::Floating | SidenavVariant::Inset => {
                    "p-2 group-data-[collapsible=Icon]:w-[calc(var(--sidenav-width-icon)+(--spacing(4))+2px)]"
                }
            },
        );

        rsx! {
            aside {
                "data-name": "Sidenav",
                "data-sidenav": data_state.as_str(),
                "data-state": if is_open() { "Expanded" } else { "Collapsed" },
                "data-side": data_side.as_str(),
                "data-collapsible": if is_open() { "" } else { data_collapsible.as_str() },
                class: "hidden md:block group peer text-sidenav-foreground",
                div { "data-name": "SidenavGap", class: "{gap_class}" }
                div {
                    "data-name": "SidenavContainer",
                    class: "{container_class}",
                    SidenavInner { variant: variant.as_str(), {children} }
                }
            }
        }
    }
}

#[component]
pub fn SidenavTrigger(
    #[props(into, optional)] title: Option<String>,
    children: Element,
) -> Element {
    let ctx = use_context::<SidenavContext>();
    rsx! {
        button {
            "data-name": "SidenavTrigger",
            class: "inline-flex gap-2 justify-center items-center -ml-1 text-sm font-medium whitespace-nowrap rounded-md transition-all outline-none disabled:opacity-50 disabled:pointer-events-none [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 shrink-0 [&_svg]:shrink-0 aria-invalid:ring-destructive/20 aria-invalid:border-destructive size-7 dark:aria-invalid:ring-destructive/40 dark:hover:bg-accent/50 hover:bg-accent hover:text-accent-foreground focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]",
            title: title.as_deref(),
            "aria-label": title.as_deref(),
            "aria-expanded": (ctx.open)(),
            onclick: move |_| ctx.toggle(),
            {children}
        }
    }
}
