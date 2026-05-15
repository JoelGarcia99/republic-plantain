use std::sync::{LazyLock, Mutex};

use axum::{
    extract::Path,
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};

use crate::dtos::snack_output::SnackOutputDto;

pub fn build_routes() -> Router {
    println!("Point reached");
    let router = Router::new()
        .route("/mostrar", get(mostrar))
        .route("/agregar", post(agregar))
        .route("/eliminar", post(eliminar))
        .route("/update", post(update))
        .route("/carrito/mostrar", get(mostrar_carrito))
        .route("/carrito/agregar", post(agregar_carrito))
        .route("/carrito/eliminar", post(eliminar_del_carrito))
        .route("/carrito/incrementar/{id}", post(incrementar_por_id))
        .route("/carrito/decrementar/{id}", post(decrementar_por_id));

    println!("Routes built {:?}", router);

    router
}

static SNACKS: LazyLock<Mutex<Vec<SnackOutputDto>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static CARRITO: LazyLock<Mutex<Vec<SnackOutputDto>>> = LazyLock::new(|| Mutex::new(Vec::new()));

pub async fn mostrar_carrito() -> (StatusCode, Json<Vec<SnackOutputDto>>) {
    return (StatusCode::OK, Json(CARRITO.lock().unwrap().clone()));
}

pub async fn agregar_carrito(body: Json<SnackOutputDto>) -> (StatusCode, Json<SnackOutputDto>) {
    let mut carrito_lock = CARRITO.lock().unwrap();
    carrito_lock.push(body.0.clone());

    (StatusCode::OK, Json(body.0.clone()))
}

pub async fn eliminar_del_carrito(body: Json<SnackOutputDto>) -> (StatusCode, Json<SnackOutputDto>) {
    let mut carrito_lock = CARRITO.lock().unwrap();
    if let Some(pos) = carrito_lock.iter().position(|snack| snack.id == body.0.id) {
        carrito_lock.remove(pos);
        return (StatusCode::OK, Json(body.0.clone()));
    }

    (StatusCode::NOT_FOUND, Json(body.0.clone()))
}

pub async fn incrementar_por_id(Path(id): Path<i32>) -> (StatusCode, Json<Option<SnackOutputDto>>) {
    let mut carrito_lock = CARRITO.lock().unwrap();
    if let Some(snack) = carrito_lock.iter().find(|snack| snack.id == id).cloned() {
        carrito_lock.push(snack.clone());
        return (StatusCode::OK, Json(Some(snack)));
    }

    (StatusCode::NOT_FOUND, Json(None))
}

pub async fn decrementar_por_id(Path(id): Path<i32>) -> (StatusCode, Json<Option<SnackOutputDto>>) {
    let mut carrito_lock = CARRITO.lock().unwrap();
    if let Some(pos) = carrito_lock.iter().position(|snack| snack.id == id) {
        let removed = carrito_lock.remove(pos);
        return (StatusCode::OK, Json(Some(removed)));
    }

    (StatusCode::NOT_FOUND, Json(None))
}

pub async fn mostrar() -> (StatusCode, Json<Vec<SnackOutputDto>>) {
    return (StatusCode::OK, Json(SNACKS.lock().unwrap().clone()));
}

pub async fn agregar(body: Json<SnackOutputDto>) -> (StatusCode, Json<SnackOutputDto>) {
    let mut snacks_lock = SNACKS.lock().unwrap();
    snacks_lock.push(body.0.clone());

    (StatusCode::OK, Json(body.0.clone()))
}

pub async fn eliminar(body: Json<SnackOutputDto>) -> (StatusCode, Json<SnackOutputDto>) {
    let mut snacks_lock = SNACKS.lock().unwrap();
    snacks_lock.retain(|snack| snack.id != body.0.id);

    (StatusCode::OK, Json(body.0.clone()))
}

pub async fn update(body: Json<SnackOutputDto>) -> (StatusCode, Json<SnackOutputDto>) {
    let mut snacks_lock = SNACKS.lock().unwrap();
    let index = snacks_lock
        .iter()
        .position(|snack| snack.id == body.0.id)
        .unwrap();
    snacks_lock[index] = body.0.clone();

    (StatusCode::OK, Json(body.0.clone()))
}

/// Initializer
pub async fn inicializar() {
    let snacks = vec![
        SnackOutputDto {
            id: 1,
            name: "Chifles Tradicionales Salados".to_string(),
            stype: "Verde".to_string(),
            price: 2.50,
        },
        SnackOutputDto {
            id: 2,
            name: "Platanitos Dulces Crujientes".to_string(),
            stype: "Maduro".to_string(),
            price: 2.75,
        },
        SnackOutputDto {
            id: 3,
            name: "Madurito con Queso y Sal Prieta".to_string(),
            stype: "Maduro".to_string(),
            price: 4.00,
        },
        SnackOutputDto {
            id: 4,
            name: "Chifles con Chucharrón".to_string(),
            stype: "Verde".to_string(),
            price: 3.50,
        },
        SnackOutputDto {
            id: 5,
            name: "Modenas de platano al ajillo".to_string(),
            stype: "Verde".to_string(),
            price: 3.00,
        },
    ];
    let mut snacks_lock = SNACKS.lock().unwrap();
    *snacks_lock = snacks;
}
