
pub mod common_api;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::HtmlCanvasElement;

// =========================
// WASM entry point
// =========================

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let window = web_sys::window()
        .expect("no global `window` exists");

    let document = window.document()
        .expect("should have a document");

    let canvas = document
        .get_element_by_id("the_canvas_id")
        .expect("canvas element not found")
        .dyn_into::<HtmlCanvasElement>()
        .expect("element is not a canvas");

    let web_options = eframe::WebOptions::default();

    eframe::WebRunner::new()
        .start(
            canvas,
            web_options,
            Box::new(|cc| {
                Ok(Box::new(common_api::MyEguiApp::new(cc)))
            }),
        )
        .await?;

    Ok(())
}
