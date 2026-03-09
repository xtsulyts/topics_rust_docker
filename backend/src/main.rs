use sqlx::PgPool;
use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use serde::{Serialize, Deserialize};
use sqlx::FromRow;

// Añadimos Debug para poder ver el estado en consola si falla algo
#[derive(Clone)] 
struct AppState {
    db: PgPool,
}

#[derive(Serialize, Deserialize, FromRow)]
pub struct Socio {
    pub id: i32,
    pub nombre: String,
    pub deuda: f64,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL debe estar configurado en el .env");

    let pool = PgPool::connect(&database_url)
        .await
        .expect("No se pudo conectar a Postgres. ¿Está el contenedor corriendo con -p 5432:5432?");

    // Preparamos el Data fuera para asegurar el tipado correcto
    let app_data = web::Data::new(AppState { db: pool });

    println!("🚀 Servidor en http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(app_data.clone()) 
            .route("/status", web::get().to(status_handler))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

async fn status_handler(data: web::Data<AppState>) -> impl Responder {
    // La macro query! necesita que DATABASE_URL esté en el entorno al compilar
    let result = sqlx::query!("SELECT 1 as id")
        .fetch_one(&data.db)
        .await;

    match result {
        Ok(row) => {
            println!("Consulta exitosa, id: {:?}", row.id);
            HttpResponse::Ok().body("DB Conectada y operando")
        },
        Err(e) => {
            eprintln!("Error de conexión a DB: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error en DB: {:?}", e))
        },
    }
}
