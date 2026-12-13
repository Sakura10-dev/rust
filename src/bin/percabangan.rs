use std::io;

fn main() {
    println!("=== Kalkulator Mini Rust");

    // 1. input angka pertama dengan penanganan error pakai "match"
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

    // 2. Pilih Operator (+,-,*,/)
    println!("Pilih operator (+, -, *, /");
    let mut op = String::new();
    io::stdin().read_line(&mut op).expect("Gagal Membaca");

    // 3. Input angka kedua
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

    // 4. Percabangan "match" untuk menentukan operasi hitung
    match op.trim() {
        "+" => println!("Hasil: {}", angka1 + angka2),
        "-" => println!("Hasil: {}", angka1 - angka2),
        "*" => println!("Hasil: {}", angka1 * angka2),
        "/" => {
            // percabangan "if" untuk mencegah pembagian dengan nol
            if angka2 == 0.0 {
                println!("Error: Tidak dapat dibagi nol!");
            } else {
                println!("Hasil: {}", angka1 / angka2);
            }
        }
        _ => println!("Operator '{}'tidak dikenal!", op.trim()),
    }
}
