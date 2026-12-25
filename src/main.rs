#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    println!("aledge.rs listening on http://{}", listener.local_addr()?);

    axum::serve(listener, aledge::app()).await
}
