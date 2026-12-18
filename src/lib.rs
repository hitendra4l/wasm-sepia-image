use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn transform(input: &[u8]) -> Vec<u8> {
    let mut bytes = input.to_vec();

    // 2. Parse key fields from the 54-byte header (little-endian)
    let pixel_offset = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let width = i32::from_le_bytes(bytes[18..22].try_into().unwrap()) as usize;
    let height = i32::from_le_bytes(bytes[22..26].try_into().unwrap()).unsigned_abs() as usize;
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().unwrap());
    let compression = u32::from_le_bytes(bytes[30..34].try_into().unwrap());

    assert_eq!(bpp, 24, "Only 24-bit BMPs are supported");
    assert_eq!(compression, 0, "Only uncompressed BMPs are supported");

    // 3. Calculate row stride (each row is padded to a multiple of 4 bytes)
    let row_size = width * 3;
    let stride = (row_size + 3) & !3;

    // 4. Modify pixels in-place (BMP stores pixels as BGR, not RGB)
    for y in 0..height {
        let row_start = pixel_offset + y * stride;
        for x in 0..width {
            let i = row_start + x * 3;
            let b = bytes[i] as f32;
            let g = bytes[i + 1] as f32;
            let r = bytes[i + 2] as f32;

            let sepia_r = (0.393 * r + 0.769 * g + 0.189 * b).min(255.0) as u8;
            let sepia_g = (0.349 * r + 0.686 * g + 0.168 * b).min(255.0) as u8;
            let sepia_b = (0.272 * r + 0.534 * g + 0.131 * b).min(255.0) as u8;

            bytes[i] = sepia_b; // Blue
            bytes[i + 1] = sepia_g; // Green
            bytes[i + 2] = sepia_r; // Red
        }
    }

    bytes
}
