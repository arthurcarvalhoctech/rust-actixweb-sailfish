// In your Actix Web handler file (e.g., src/main.rs)
use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use sailfish::{TemplateOnce};
// Ensure Template trait is in scope

// Define your template struct, derivin
#[derive(TemplateOnce)]
#[template(path = "home.stpl")] // Link to your template file
struct HomeTemplate {
    name: String,
}

// Assuming HomeTemplate is defined as shown above
// use crate::templates::home::HomeTemplate; // Adjust path as needed

async fn index() -> impl Responder {

    HttpResponse::Ok().body(
        HomeTemplate {
            name: "world".to_string(),
        }
        .render_once()
        .unwrap()
    )
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().route("/", web::get().to(index)))
        .bind("127.0.0.1:8088")?
        .run()
        .await
}
