use blake3;
use std::fs;
use std::io::Read;

use image::ImageReader;

pub fn create_test_asset() {
    let img_file: fs::File = fs::File::open("Ressources/MakeMyTieRs-Logo.png").expect("67");
    println!("{}", get_image_hash(img_file))
}

fn get_image_hash(img_file: fs::File) -> String {
    let mut hasher = blake3::Hasher::new();

    return String::from(
        hasher
            .update_reader(img_file)
            .unwrap()
            .finalize()
            .to_string(),
    );
}
