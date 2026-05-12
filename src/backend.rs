use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "server")]
pub async fn get_db_pool()  -> sqlx::PgPool{
    use sqlx::Executor;
    use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;
 dotenvy::dotenv().ok();
    let db_connection_str = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://dbuser:dbpass@localhost:5432/dioxusdb".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");

  pool
}


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Dog {
    pub id: i32,
    pub url: String,
}
// Expose a `save_dog` endpoint on our server that takes an "image" parameter
#[post("/api/save_dog")]
pub async fn save_dog(image: String) -> Result<()> {

    let pool = get_db_pool().await; 
    match sqlx::query!("INSERT INTO dogs (url) values ($1)", image)
        .execute(&pool)
        .await{
            Ok(res) => info!("插入成功: {:?}", res),
            Err(e) => {
            error!("数据库报错详情: {:?}", e);
        }}
    let users = sqlx::query_as!(Dog, "SELECT id,url FROM dogs")
        .fetch_all(&pool)
        .await?;
    info!("{users:?}");



    use std::io::Write;

    // Open the `dogs.txt` file in append-only mode, creating it if it doesn't exist;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open("dogs.txt")
        .unwrap();

    // And then write a newline to it with the image url
    file.write_fmt(format_args!("{image}\n"));

    Ok(())
}

#[post("/api/list_dogs")]
pub async fn list_dogs() -> Result<Vec<Dog>> {
    let pool = get_db_pool().await; 
    let dogs:Vec<Dog> = sqlx::query_as!(Dog, "SELECT id,url FROM dogs")
        .fetch_all(&pool)
        .await?;
    info!("{dogs:?}");
    Ok(dogs)

}