use gtk4::{gdk::MemoryTexture, glib};
use image::{DynamicImage, GenericImageView};

pub fn create_gtk_picture_from_dynamic(img: DynamicImage) -> gtk4::Picture {
    let (width, height) = img.dimensions();

    let rgba_data = img.as_bytes().to_vec();

    let bytes = glib::Bytes::from(&rgba_data);

    let texture = MemoryTexture::new(
        width as i32,
        height as i32,
        gtk4::gdk::MemoryFormat::R8g8b8,
        &bytes,
        (width * 4) as usize,
    );

    gtk4::Picture::for_paintable(&texture)
}
