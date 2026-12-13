use std::io;

fn main() {
    println!("=== Kalkulator Mini Rust");

    println!("Masukkan angka pertama");
    let mut input1 = String::new();
    io::stdin().read_line(&mut input1).expect("Gagal membaca");

    let angka1: f64 = match input1.trim().parse() {
        Ok(nilai) => nilai,
        Err(_) => {
            println!("Input pertama bukan angka! Otomatis diisi 0.");
            0.0
        }
    };

    println!("Pilih operator (+, -, *, /");
    let mut op = String::new();
    io::stdin().read_line(&mut op).expect("Gagal Membaca");

    println!("Masukkan angka kedua:");
    let mut input2 = String::new();
    io::stdin().read_line(&mut input2).expect("Gagal Memabca");

    let angka2: f64 = match input2.trim().parse() {
        Ok(nilai) => nilai,
        Err(_) => {
            println!("Input kedua bukan angka! Otomatis diisi 0.");
            0.0
        }
    };

    match op.trim() {
        "+" => println!("Hasil: {}", angka1 + angka2),
        "-" => println!("Hasil: {}", angka1 - angka2),
        "*" => println!("Hasil: {}", angka1 * angka2),
        "/" => {
            if angka2 == 0.0 {
                println!("Error: Tidak dapat dibagi nol!");
            } else {
                println!("Hasil: {}", angka1 / angka2);
            }
        }
        _ => println!("Operator '{}'tidak dikenal!", op.trim()),
    }
}
