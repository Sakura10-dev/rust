use std::io;

pub fn jalankan() {
    println!("\n--- Program Perulangan ---");
    println!("Silahkan pilih perulangan:");
    println!("1. For");
    println!("2. While");

    let pilihan = baca_angka("Masukkan pilihan (1 atau 2):");
    let mulai = baca_angka("Perulangan dimulai dari berapa:");
    let sampai = baca_angka("Sampai berapa perulangan:");

    match pilihan {
        1 => {
            println!("\nMenjalankan FOR ({} sampai {}):", mulai, sampai);
            if mulai <= sampai {
                for i in mulai..=sampai {
                    println!("Iterasi For ke-{}", i);
                }
            } else {
                for i in (sampai..=mulai).rev() {
                    println!("Iterasi For mundur ke-{}", i);
                }
            }
        }
        2 => {
            println!("\nMenjalankan WHILE ({} sampai {}):", mulai, sampai);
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
        _ => println!("Pilihan perulangan tidak valid! Harap pilih 1 atau 2."),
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
            Err(_) => println!("Input harus berupa angka bulat! Coba lagi."),
        }
    }
}
