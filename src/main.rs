use actix_web::{
    App, HttpResponse, HttpServer, Responder, guard,
    web::{self, Json, Path},
};
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, prelude::FromRow};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = db().await;

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route(
                "/",
                web::get().to(|| async { HttpResponse::Ok().body("TODO APP") }),
            )
            .route("/delete/{id}", web::delete().to(delete_todo))
            .service(
                web::scope("/todo")
                    .guard(guard::Get())
                    .route("/list", web::get().to(get_todo_list))
                    .route("list/{id}", web::get().to(get_single_todo)),
            )
            .service(
                web::scope("/todo")
                    .guard(guard::Post())
                    .route("/add", web::post().to(add_todo))
                    .route("/update/{id}", web::post().to(update_todo)),
            )
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}

async fn db() -> SqlitePool {
    let pool = sqlx::sqlite::SqlitePool::connect("sqlite://db.sqlite")
        .await
        .unwrap();

    sqlx::query(
        " CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            content TEXT
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    pool
}

async fn get_todo_list(pool: web::Data<SqlitePool>) -> impl Responder {
    let todos: Vec<Todo> = sqlx::query_as("SELECT * FROM todos")
        .fetch_all(pool.get_ref())
        .await
        .unwrap();

    let todos_json = serde_json::to_string(&todos).unwrap();

    HttpResponse::Ok().body(todos_json)
}

async fn add_todo(todo: Json<TodoRequest>, pool: web::Data<SqlitePool>) -> impl Responder {
    sqlx::query("INSERT INTO todos (content) VALUES (?1)")
        .bind(&todo.content)
        .execute(pool.get_ref())
        .await
        .unwrap();

    HttpResponse::Ok().body("data added successfully")
}

async fn get_single_todo(id: Path<i32>, pool: web::Data<SqlitePool>) -> impl Responder {
    let id = id.into_inner();
    let rows: Vec<Todo> = sqlx::query_as("SELECT * FROM todos WHERE id = ?1")
        .bind(&id)
        .fetch_all(pool.get_ref())
        .await
        .unwrap();

    if rows.len() == 0 {
        let msg = format!("no todo find at id = {}", id);
        HttpResponse::NotFound().body(msg)
    } else {
        let todo_json = serde_json::to_string(&rows[0]).unwrap();
        HttpResponse::Ok().body(todo_json)
    }
}

async fn delete_todo(id: Path<i32>, pool: web::Data<SqlitePool>) -> impl Responder {
    let id = id.into_inner();
    let rows: Vec<Todo> = sqlx::query_as("SELECT * FROM todos WHERE id = ?1")
        .bind(&id)
        .fetch_all(pool.get_ref())
        .await
        .unwrap();

    if rows.len() == 0 {
        let msg = format!("no todo find at id = {}", id);
        HttpResponse::NotFound().body(msg)
    } else {
        sqlx::query("DELETE FROM todos WHERE id = ?1")
            .bind(&id)
            .execute(pool.get_ref())
            .await
            .unwrap();
        HttpResponse::Ok().body("todo deleted successfully!!")
    }
}

async fn update_todo(
    id: Path<i32>,
    pool: web::Data<SqlitePool>,
    todo: Json<TodoRequest>,
) -> impl Responder {
    let id = id.into_inner();
    let rows: Vec<Todo> = sqlx::query_as("SELECT * FROM todos WHERE id = ?1")
        .bind(&id)
        .fetch_all(pool.get_ref())
        .await
        .unwrap();

    if rows.len() == 0 {
        let msg = format!("no todo find at id = {}", id);
        HttpResponse::NotFound().body(msg)
    } else {
        sqlx::query("UPDATE todos SET content = ?1 WHERE id = ?2")
            .bind(&todo.content)
            .bind(&id)
            .execute(pool.get_ref())
            .await
            .unwrap();
        HttpResponse::Ok().body("todo update successfully!!")
    }
}

#[derive(Serialize, FromRow)]
struct Todo {
    id: i32,
    content: String,
}

#[derive(Deserialize)]
struct TodoRequest {
    content: String,
}
