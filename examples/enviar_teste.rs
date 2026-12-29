//! Envia os e-mails da página "Testes": `cargo run --example enviar_teste -- [porta]`

use inboxide::exemplos::Exemplo;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let porta = std::env::args().nth(1).map_or(Ok(1025), |p| p.parse())?;
    for exemplo in Exemplo::TODOS {
        exemplo.enviar(porta).await?;
        println!("{exemplo:?}: enviado para 127.0.0.1:{porta}");
    }
    Ok(())
}
