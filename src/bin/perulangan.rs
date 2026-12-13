use std::io;

fn main() {
    println!("=== program Perulangan Rust ==");
    println!("Silahkan Pilih Jenis Perulangan");
    println!("1. For");
    println!("2. While");

    let pilihan = baca_angka("Masukkan Pilihan anda (1 atau 2):");

    let mulai = baca_angka("Perulangan dimulai dari berapa");
    let sampai = baca_angka("Sampai berapa perulangan");

    match pilihan {
        1 => jalankan_for(mulai, sampai),
        2 => jalankan_while(mulai, sampai),
        _ => println!("Pilihan tidak valid! Harap pilih 1 atau 2."),
    }
}
fn baca_angka(pesan: &str) -> i32 {
    loop {
        println!("{}", pesan);
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Gagal membaca input");

        match input.trim().parse() {
            Ok(angka) => return angka,
            Err(_) => println!("Input harus berupa angka buat! Coba Lagi"),
        }
    }
}

fn jalankan_for(mulai: i32, sampai: i32) {
    println!(
        "\n--- Menjalankan Perulangan FOR ({} sampai {}) ---",
        mulai, sampai
    );
    if mulai <= sampai {
        for i in mulai..=sampai {
            println!("Iterasi FOr ke-{}", i)
        }
    } else {
        for i in (sampai..=mulai).rev() {
            println!("Iterasi For mundur ke-{}", i);
        }
    }
}

fn jalankan_while(mulai: i32, sampai: i32) {
    println!(
        "\n--- Menjalankan Perulangan WHILE ({} sampai {}) ---",
        mulai, sampai
    );
    let mut i = mulai;
    if mulai <= sampai {
        while i <= sampai {
            println!("Iterasi While ke-{}", i);
            i += 1;
        }
    } else {
        while i >= sampai {
            println!("Iterasi While mundur ke-{}", i);
            i -= 1;
        }
    }
}
