//wsl2 ubuntu
use std::{f64::consts::E, time::SystemTime};
use syscalls::{Sysno, syscall};
fn random() -> u128 {
    let random = 
    match std::time::SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        Ok(n) => n.as_nanos() % 100 ,
        Err(_) => panic!("did u just change systemclock before 1972?")
    }; 
    random+1
}
fn main() {
    let mut attempt = 0;
    let mut buffer: [u8; 128] =[0u8; 128];
    let mut sizeread = 0;
    loop {
        match unsafe { syscall!(Sysno::read, 0, buffer.as_mut_ptr(), buffer.len()) } {
            Ok(0) => println!("pas compris se state encore dans ce cas d utilisation"),
            Ok(n) => { println!("{} octets", n); sizeread = n }
            Err(e) => eprintln!("erreur: {}", e)
        }
        let mut i: i32 = 0;
        let strbuffer = match std::str::from_utf8(&buffer[..sizeread]){
            Ok(s) => s,
            Err(_e) => "invalide",
        };
        println!("{}", strbuffer);
        if !strbuffer.is_empty() && strbuffer.bytes().all(|b| b.is_ascii_digit()) && strbuffer.len() < 3 {
            println!("le string est valide ")
        } else {
            println!("le string est pas valide")
        }

        attempt+=1;
        if attempt == 3{
            break;
        } 
    }
}
