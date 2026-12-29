//! Põe o ícone e o nome no executável de Windows.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=icones/icone.ico");
    println!("cargo::rerun-if-env-changed=DIOXUS_PRODUCT_NAME");

    // O `dx` já junta estes recursos, a partir do Dioxus.toml. Duas cópias falham na ligação.
    let com_dx = std::env::var_os("DIOXUS_PRODUCT_NAME").is_some();
    if com_dx || std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut recursos = winresource::WindowsResource::new();
    recursos
        // É neste número que o Dioxus procura o ícone da janela.
        .set_icon_with_id("icones/icone.ico", "32512")
        .set("ProductName", "Inboxide")
        .set("FileDescription", "Inboxide");
    if let Err(erro) = recursos.compile() {
        // Sem o compilador de recursos, a aplicação funciona na mesma, com o ícone genérico.
        println!("cargo::warning=O executável fica sem ícone: {erro}");
    }
}
