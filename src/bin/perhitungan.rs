use std::io;

pub fn jalankan() {
    println!("\n--- Program Perhitungan ---");
    let angka1 = baca_angka("Masukkan angka pertama:");

    println!("Pilih operator (+, -, *, /):");
    let mut op = String::new();
    io::stdin().read_line(&mut op).expect("Gagal membaca");

    let angka2 = baca_angka("Masukkan angka kedua:");

    match op.trim() {
        "+" => println!("Hasil: {} + {} = {}", angka1, angka2, angka1 + angka2),
        "-" => println!("Hasil: {} - {} = {}", angka1, angka2, angka1 - angka2),
        "*" => println!("Hasil: {} * {} = {}", angka1, angka2, angka1 * angka2),
        "/" => {
            if angka2 == 0.0 {
                println!("Error: Tidak bisa membagi dengan nol!");
            } else {
                println!("Hasil: {} / {} = {}", angka1, angka2, angka1 / angka2);
            }
        }
        _ => println!("Operator '{}' tidak dikenal!", op.trim()),
    }
}

fn baca_angka(pesan: &str) -> f64 {
    loop {
        println!("{}", pesan);
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Gagal membaca input");

        match input.trim().parse() {
            Ok(angka) => return angka,
            Err(_) => println!("Input harus berupa angka! Coba lagi."),
        }
    }
}
