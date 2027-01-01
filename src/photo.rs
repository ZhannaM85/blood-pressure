//! Decode a camera or gallery photo in the browser and read the UA-780 LCD.
//! The pixels stay in memory; nothing is uploaded or stored.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, ImageBitmap, ImageBitmapOptions, ImageOrientation,
};

use crate::lcd::{MonitorReading, ReadError, read_rgba};

const MAX_SIDE: u32 = 1280;

pub async fn read_file(file: web_sys::File) -> Result<MonitorReading, ReadError> {
    let Some((width, height, rgba)) = rgba_from_file(&file).await else {
        return Err(ReadError::Unreadable);
    };
    read_rgba(width, height, &rgba)
}

async fn rgba_from_file(file: &web_sys::File) -> Option<(u32, u32, Vec<u8>)> {
    if let Some(bitmap) = image_bitmap(file).await {
        return rgba_from_bitmap(&bitmap);
    }
    rgba_from_image(file).await
}

async fn image_bitmap(file: &web_sys::File) -> Option<ImageBitmap> {
    let window = web_sys::window()?;
    let options = ImageBitmapOptions::new();
    options.set_image_orientation(ImageOrientation::FromImage);
    let promise = window
        .create_image_bitmap_with_blob_and_image_bitmap_options(file, &options)
        .or_else(|_| window.create_image_bitmap_with_blob(file))
        .ok()?;
    JsFuture::from(promise)
        .await
        .ok()?
        .dyn_into::<ImageBitmap>()
        .ok()
}

fn rgba_from_bitmap(bitmap: &ImageBitmap) -> Option<(u32, u32, Vec<u8>)> {
    let src_w = bitmap.width();
    let src_h = bitmap.height();
    if src_w < 48 || src_h < 48 {
        return None;
    }
    let scale = (MAX_SIDE as f32 / src_w.max(src_h) as f32).min(1.0);
    let width = ((src_w as f32 * scale).round() as u32).max(1);
    let height = ((src_h as f32 * scale).round() as u32).max(1);
    let (_canvas, context) = canvas_2d(width, height)?;
    context
        .draw_image_with_image_bitmap_and_dw_and_dh(
            bitmap,
            0.0,
            0.0,
            f64::from(width),
            f64::from(height),
        )
        .ok()?;
    image_data(&context, width, height)
}

async fn rgba_from_image(file: &web_sys::File) -> Option<(u32, u32, Vec<u8>)> {
    let url = web_sys::Url::create_object_url_with_blob(file).ok()?;
    let image = web_sys::HtmlImageElement::new().ok()?;
    let image_for_load = image.clone();
    let loaded = js_sys::Promise::new(&mut |resolve, reject| {
        let onload = wasm_bindgen::closure::Closure::once(move || {
            let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
        });
        let onerror = wasm_bindgen::closure::Closure::once(move || {
            let _ = reject.call0(&wasm_bindgen::JsValue::NULL);
        });
        image_for_load.set_onload(Some(onload.as_ref().unchecked_ref()));
        image_for_load.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        onload.forget();
        onerror.forget();
    });
    image.set_src(&url);
    let result = JsFuture::from(loaded).await;
    let _ = web_sys::Url::revoke_object_url(&url);
    result.ok()?;
    let src_w = image.natural_width();
    let src_h = image.natural_height();
    if src_w < 48 || src_h < 48 {
        return None;
    }
    let scale = (MAX_SIDE as f32 / src_w.max(src_h) as f32).min(1.0);
    let width = ((src_w as f32 * scale).round() as u32).max(1);
    let height = ((src_h as f32 * scale).round() as u32).max(1);
    let (_canvas, context) = canvas_2d(width, height)?;
    context
        .draw_image_with_html_image_element_and_dw_and_dh(
            &image,
            0.0,
            0.0,
            f64::from(width),
            f64::from(height),
        )
        .ok()?;
    image_data(&context, width, height)
}

fn canvas_2d(width: u32, height: u32) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let document = web_sys::window()?.document()?;
    let canvas = document
        .create_element("canvas")
        .ok()?
        .dyn_into::<HtmlCanvasElement>()
        .ok()?;
    canvas.set_width(width);
    canvas.set_height(height);
    let context = canvas
        .get_context("2d")
        .ok()??
        .dyn_into::<CanvasRenderingContext2d>()
        .ok()?;
    Some((canvas, context))
}

fn image_data(
    context: &CanvasRenderingContext2d,
    width: u32,
    height: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let data = context
        .get_image_data(0.0, 0.0, f64::from(width), f64::from(height))
        .ok()?;
    Some((width, height, data.data().0))
}
