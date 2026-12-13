use std::io;

#[path = "bin/perhitungan.rs"]
mod perhitungan;

#[path = "bin/perulangan.rs"]
mod perulangan;

fn main() {
    loop {
        println!("\n=================================");
        println!("  Menu Utama Belajar RUST");
        println!("====================================");
        println!("1. Program Perhitungan");
        println!("2. Program Perulangan");
        println!("0. Keluar");

        let mut input = String::new();
        println!("Pilih menu (0, 1, atau 2) :");
        io::stdin()
            .read_line(&mut input)
            .expect("Gagal membaca input");

        match input.trim() {
            "1" => perhitungan::jalankan(),
            "2" => perulangan::jalankan(),
            "0" => {
                println!("Terima kasih! Program selesai.");
                break;
            }
            _ => println!("Pilihan tidak tersedia! Silahkan pilih 0, 1, atau 2"),
        }
    }
}
