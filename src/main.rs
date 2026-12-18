mod api;
mod app;
mod components;
mod components_cs;
mod features;
mod pages;

#[tokio::main]
async fn main() {
    topcoat::start(app::router()).await.unwrap();
}
