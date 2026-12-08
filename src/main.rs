#[macro_use]
extern crate rocket;

use rocket::{fairing::AdHoc, http::Status, State};
use sqlx::{postgres::PgConnectOptions, PgPool};
use std::env;

#[get("/")]
fn index() -> rocket::response::content::RawHtml<&'static str> {
    rocket::response::content::RawHtml(r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>OpenBSD Rust Server</title>
            <meta charset="UTF-8">
        </head>
        <body>
            <h1>Hello from OpenBSD!</h1>
            <p>Your Rust Rocket web server is working.</p>
            <p>Running inside UTM on macOS.</p>
        </body>
        </html>
    "#)
}

#[get("/health")]
fn health() -> &'static str {
    info!(
        event = "health_check",
        route = "/health",
        "Health endpoint called"
    );
    "OK"
}

#[get("/db-health")]
async fn db_health(pool: &State<PgPool>) -> Result<&'static str, Status> {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool.inner())
        .await
    {
        Ok(_) => Ok("OK"),
        Err(_) => {
            error!("PostgreSQL health check failed");
            Err(Status::ServiceUnavailable)
        }
    }
}

#[catch(404)]
fn not_found() -> rocket::response::content::RawHtml<&'static str> {
    rocket::response::content::RawHtml(r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <meta name="viewport" content="width=device-width, initial-scale=1">
            <title>404 - Page Not Found</title>
            <style>
                body {
                    font-family: sans-serif;
                    background: #f4f4f4;
                    color: #333;
                    text-align: center;
                    padding: 80px 20px;
                }
                h1 { font-size: 4rem; margin-bottom: 10px; }
                p { font-size: 1.2rem; }
                a { color: #0066cc; }
            </style>
        </head>
        <body>
            <h1>404</h1>
            <p>Sorry, the page you're looking for could not be found.</p>
            <p><a href="/">Return to homepage</a></p>
        </body>
        </html>
    "#)
}

#[catch(500)]
fn internal_error() -> rocket::response::content::RawHtml<&'static str> {
    rocket::response::content::RawHtml(r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <meta name="viewport" content="width=device-width, initial-scale=1">
            <title>500 - Internal Server Error</title>
            <style>
                body {
                    font-family: sans-serif;
                    background: #f4f4f4;
                    color: #333;
                    text-align: center;
                    padding: 80px 20px;
                }
                h1 { font-size: 4rem; margin-bottom: 10px; }
                p { font-size: 1.2rem; }
                a { color: #0066cc; }
            </style>
        </head>
        <body>
            <h1>500</h1>
            <p>Sorry, something went wrong on our server.</p>
            <p>We're working to fix the problem.</p>
            <p><a href="/">Return to homepage</a></p>
        </body>
        </html>
    "#)
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/", routes![index, health, db_health])
        .register("/", catchers![not_found, internal_error])
        .attach(AdHoc::try_on_ignite("PostgreSQL connection", |rocket| async move {
            if let Err(_) = dotenvy::from_path("/etc/rocket/rocket.env") {
                error!("Could not load PostgreSQL environment file");
                return Err(rocket);
            }

            let host = match env::var("PGHOST") {
                Ok(value) => value,
                Err(_) => {
                    error!("PGHOST is not configured");
                    return Err(rocket);
                }
            };

            let port = match env::var("PGPORT")
                .ok()
                .and_then(|value| value.parse::<u16>().ok())
            {
                Some(value) => value,
                None => {
                    error!("PGPORT is missing or invalid");
                    return Err(rocket);
                }
            };

            let user = match env::var("PGUSER") {
                Ok(value) => value,
                Err(_) => {
                    error!("PGUSER is not configured");
                    return Err(rocket);
                }
            };

            let password = match env::var("PGPASSWORD") {
                Ok(value) => value,
                Err(_) => {
                    error!("PGPASSWORD is not configured");
                    return Err(rocket);
                }
            };

            let database = match env::var("PGDATABASE") {
                Ok(value) => value,
                Err(_) => {
                    error!("PGDATABASE is not configured");
                    return Err(rocket);
                }
            };

            let options = PgConnectOptions::new()
                .host(&host)
                .port(port)
                .username(&user)
                .password(&password)
                .database(&database);

            match PgPool::connect_with(options).await {
                Ok(pool) => {
                    info!("PostgreSQL connection established");
                    Ok(rocket.manage(pool))
                }
                Err(_) => {
                    error!("Could not connect to PostgreSQL; check database settings");
                    Err(rocket)
                }
            }
        }))
}
