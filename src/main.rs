use image::Luma;
use qrcode::render::unicode;
use qrcode::QrCode;
use std::fs;
use std::io::{self, Write};

fn main() {
    loop {
        println!("QRコードにするurlなどを入力してください。(^C で終了)");
        print!("> ");
        std::io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input = input.trim();
        let code = QrCode::new(input).unwrap();
        let image = code.render::<Luma<u8>>().build();

        let dir = r"C:\Users\5106k\OneDrive\Desktop\madeQR";
        let base = "qrcode";
        let mut path = format!("{}\\{}", dir, base);
        let mut count = 1;
        while fs::metadata(&path).is_ok() {
            path = format!("{}\\{}_{}", dir, base, count);
            count += 1;
        }
        fs::create_dir_all(&path).unwrap();
        let path = format!(r"{}\qrcode.png", &path);
        image.save(&path).unwrap();
        println!("画像を保存しました: {}", path);

        let string = code.render::<unicode::Dense1x2>().build();
        println!("{}", string);
    }
}
