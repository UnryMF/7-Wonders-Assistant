//! Bridge to the host: Tauri commands on the phone, browser APIs as a
//! fallback so the UI can be developed and tested with `trunk serve`.

use serde::Serialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

const STORAGE_KEY: &str = "wonders-data";

pub fn is_tauri() -> bool {
    web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"__TAURI__".into()).ok())
        .is_some_and(|v| !v.is_undefined())
}

fn js_error(v: JsValue) -> String {
    v.as_string()
        .or_else(|| js_sys::JSON::stringify(&v).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "unknown error".into())
}

async fn invoke<A: Serialize>(cmd: &str, args: &A) -> Result<JsValue, String> {
    let args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    tauri_invoke(cmd, args).await.map_err(js_error)
}

#[derive(Serialize)]
struct NoArgs {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveArgs<'a> {
    json: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportArgs<'a> {
    file_name: &'a str,
    contents: &'a str,
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Read the saved app data (JSON), if any.
pub async fn load() -> Result<Option<String>, String> {
    if is_tauri() {
        let v = invoke("load_data", &NoArgs {}).await?;
        Ok(v.as_string())
    } else {
        Ok(local_storage().and_then(|s| s.get_item(STORAGE_KEY).ok().flatten()))
    }
}

/// Persist the app data (JSON).
pub async fn save(json: String) -> Result<(), String> {
    if is_tauri() {
        invoke("save_data", &SaveArgs { json: &json }).await.map(|_| ())
    } else {
        local_storage()
            .ok_or("no localStorage")?
            .set_item(STORAGE_KEY, &json)
            .map_err(js_error)
    }
}

/// Hand a CSV file to the system. `share = true` opens the Android share
/// sheet (e-mail, Drive, messengers…); otherwise the file is saved to
/// Downloads. Returns a user-facing location or file name.
pub async fn export_csv(file_name: &str, contents: &str, share: bool) -> Result<String, String> {
    if is_tauri() {
        let cmd = if share { "share_csv" } else { "save_csv" };
        let v = invoke(cmd, &ExportArgs { file_name, contents }).await?;
        Ok(v.as_string().unwrap_or_else(|| file_name.to_string()))
    } else {
        browser_download(file_name, contents)?;
        Ok(file_name.to_string())
    }
}

fn browser_download(file_name: &str, contents: &str) -> Result<(), String> {
    let parts = js_sys::Array::of1(&JsValue::from_str(contents));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("text/csv;charset=utf-8");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts).map_err(js_error)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js_error)?;
    let document = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    let a: web_sys::HtmlAnchorElement = document.create_element("a").map_err(js_error)?.unchecked_into();
    a.set_href(&url);
    a.set_download(file_name);
    a.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}

/// Route the Android back button to `handler` (Tauri only). Returns false
/// when not running inside Tauri.
pub fn on_back_button(handler: impl Fn() + 'static) -> bool {
    if !is_tauri() {
        return false;
    }
    let register = || -> Result<(), JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let tauri = js_sys::Reflect::get(&window, &"__TAURI__".into())?;
        let app = js_sys::Reflect::get(&tauri, &"app".into())?;
        let f: js_sys::Function = js_sys::Reflect::get(&app, &"onBackButtonPress".into())?.dyn_into()?;
        let cb = Closure::<dyn Fn(JsValue)>::new(move |_| handler());
        let _ = f.call1(&app, cb.as_ref());
        cb.forget();
        Ok(())
    };
    register().is_ok()
}

/// Close the app (back button on the home screen).
pub async fn exit_app() {
    if is_tauri() {
        let _ = invoke("exit_app", &NoArgs {}).await;
    }
}

pub fn now_ms() -> i64 {
    js_sys::Date::now() as i64
}

/// Local offset east of UTC, in minutes.
pub fn tz_offset() -> i32 {
    -(js_sys::Date::new_0().get_timezone_offset() as i32)
}

pub fn random_seed() -> u64 {
    let a = (js_sys::Math::random() * 9_007_199_254_740_992.0) as u64;
    a ^ (now_ms() as u64).rotate_left(29)
}

pub fn local_datetime(ms: i64) -> String {
    wonders_core::date::format_datetime(ms, tz_offset())
}
