// src/lib.rs

use image::{load_from_memory, DynamicImage, ImageFormat};
use rustface::{Detector, ImageData, Model}; // Import the Model struct
use std::io::Cursor; // Import Cursor for reading from a buffer
use wasm_bindgen::prelude::*;

// A helper function to log messages to the browser's developer console.
fn log(s: &str) {
    web_sys::console::log_1(&s.into());
}

/// This is the main function that will be exported to JavaScript.
/// It takes the raw bytes of an image and the raw bytes of the model file as input.
/// It returns the resulting cropped and compressed WebP image as a byte vector.
#[wasm_bindgen]
pub fn detect_and_crop(image_data: &[u8], model_data: &[u8]) -> Result<Vec<u8>, JsValue> {
    log("Step 1: Received image and model data in Rust.");

    // Load the image from the byte buffer.
    let img: DynamicImage = load_from_memory(image_data)
        .map_err(|e| JsValue::from_str(&format!("Failed to load image: {}", e)))?;
    log("Step 2: Successfully loaded image from buffer.");

    // First, create a Model object from the raw model data buffer using a Cursor.
    // let model = Model::from_reader(Cursor::new(model_data))
    //     .map_err(|e| JsValue::from_str(&format!("Failed to create model from buffer: {}", e)))?;
    // log("Step 3: Successfully created face model from buffer.");
    let model = rustface::read_model(Cursor::new(model_data))
        .map_err(|e| JsValue::from_str(&format!("Failed to create model from buffer: {}", e)))?;
    log("Step 3: Successfully created face model from buffer.");

    // Then, create the detector using that model.
    let mut detector = rustface::create_detector_with_model(model);
    log("Step 4: Successfully created face detector.");

    // Convert the image to grayscale for the detector.
    let gray_img = img.to_luma8();
    let image_data = ImageData::new(&gray_img, gray_img.width(), gray_img.height());

    // Detect faces.
    let faces = detector.detect(&image_data);
    if faces.is_empty() {
        return Err(JsValue::from_str("No faces were detected."));
    }
    log(&format!("Step 5: Detected {} face(s).", faces.len()));

    // Crop the face from the original color image.
    let face_bbox = faces[0].bbox();
    let cropped_img = img.crop_imm(
        face_bbox.x() as u32,
        face_bbox.y() as u32,
        face_bbox.width() as u32,
        face_bbox.height() as u32,
    );
    log("Step 6: Cropped face from original image.");

    // Compress the cropped face to WebP format.
    let mut webp_buffer = Vec::new();
    cropped_img
        .write_to(
            &mut std::io::Cursor::new(&mut webp_buffer),
            ImageFormat::WebP,
        )
        .map_err(|e| JsValue::from_str(&format!("Failed to encode to WebP: {}", e)))?;
    log("Step 7: Compressed cropped face to WebP. Returning to JS.");

    Ok(webp_buffer)
}
