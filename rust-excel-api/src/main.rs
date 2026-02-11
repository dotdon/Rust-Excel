use rust_excel_api::app;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = app();

    let addr = "0.0.0.0:3001";
    println!("rust-excel-api listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
