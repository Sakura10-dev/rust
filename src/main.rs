use std::io;

fn main() {
    println!("== Program Aritmatika Sederhana");

    // 1. Membaca inputan pertama
    println!("Masukkan angka pertama :");
    let mut input1 = String::new();
    io::stdin()
        .read_line(&mut input1)
        .expect("gagal membaca input pertama");
    // 2. Membaca Inputan kedua
    println!("Masukkan angka kedua :");
    let mut input2: String = String::new();
    io::stdin()
        .read_line(&mut input2)
        .expect("Gagal input angka kedua");
    // 3. Mengubah text (string) mejadi angka bulat (i32)
    let angka1: i32 = input1
        .trim()
        .parse()
        .expect("Harapa Masukkan angka yang valid");
    let angka2: i32 = input2
        .trim()
        .parse()
        .expect("Harap masukkan angka yang valid");
    // 4. Menjumlahkan dan menampilkan hasil
    let hasil = tambah(angka1, angka2);
    println!("Hasil {} + {} = {}", angka1, angka2, hasil)
}

fn tambah(a: i32, b: i32) -> i32 {
    a + b
}
