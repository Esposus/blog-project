mod application;
mod data;
mod domain;
mod infrastructure;
mod presentation;

use crate::blog::blog_service_server::BlogServiceServer;
use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use actix_web_httpauth::middleware::HttpAuthentication;
use application::{auth_service::AuthService, blog_service::BlogService};
use data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository};
use dotenvy::dotenv;
use infrastructure::{database, jwt::JwtService, logging};
use presentation::grpc_service::GrpcBlogService;
use presentation::http_handlers;
use presentation::middleware::jwt_validator;
use std::env;
use std::sync::Arc;
use tonic::transport::Server;

pub mod blog {
    tonic::include_proto!("blog");
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    logging::init_logging();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let pool = database::create_pool(&database_url)
        .await
        .expect("Failed to create pool");
    database::run_migrations(&pool)
        .await
        .expect("Migrations failed");

    let jwt_service = Arc::new(JwtService::new(&jwt_secret));
    let user_repo = Arc::new(PostgresUserRepository::new(pool.clone()));
    let post_repo = Arc::new(PostgresPostRepository::new(pool.clone()));

    let auth_service = Arc::new(AuthService::new(user_repo, jwt_service.clone()));
    let blog_service = Arc::new(BlogService::new(post_repo));

    // Клоны для HTTP-сервера, чтобы оригиналы остались для gRPC
    let auth_service_http = auth_service.clone();
    let blog_service_http = blog_service.clone();
    let jwt_service_clone = jwt_service.clone();

    // HTTP аутентификация с перемещением jwt_service в замыкание
    let http_auth = HttpAuthentication::bearer(move |req, cred| {
        let jwt = jwt_service_clone.clone();
        async move { jwt_validator(req, cred, jwt).await }
    });

    // HTTP сервер
    let http_server = HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);
        App::new()
            .wrap(Logger::default())
            .wrap(cors)
            .app_data(web::Data::new(auth_service_http.clone()))
            .app_data(web::Data::new(blog_service_http.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/register", web::post().to(http_handlers::register))
                    .route("/login", web::post().to(http_handlers::login)),
            )
            .service(
                web::scope("/api/posts")
                    .route("", web::get().to(http_handlers::list_posts))
                    .route("/{id}", web::get().to(http_handlers::get_post))
                    .service(
                        web::scope("")
                            .wrap(http_auth.clone())
                            .route("", web::post().to(http_handlers::create_post))
                            .route("/{id}", web::put().to(http_handlers::update_post))
                            .route("/{id}", web::delete().to(http_handlers::delete_post)),
                    ),
            )
    })
    .bind(("0.0.0.0", 8080))?
    .run();

    // gRPC сервер
    let grpc_service = GrpcBlogService::new(auth_service, blog_service);
    let grpc_server = Server::builder()
        .add_service(BlogServiceServer::new(grpc_service))
        .serve("0.0.0.0:50051".parse().unwrap());

    println!("HTTP server on 0.0.0.0:8080, gRPC server on 0.0.0.0:50051");
    tokio::select! {
        res = http_server => res?,
        res = grpc_server => res.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?,
    }
    Ok(())
}
