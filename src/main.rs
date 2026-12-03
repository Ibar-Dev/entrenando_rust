use std::{
    fmt::format,
    io::{self, BufRead, Write},
};

fn main() {
    print!("Escribe algo: ");

    io::stdout()
        .flush()
        .map_err(|e| format!("Error al vaciar salida: {e}"))?;

    let mut buffer = String::new();
    let bytes = io::stdin()
        .lock()
        .read_line(&mut buffer)
        .map_err(|e| format("Error al leer entrada: {e}"));
    if bytes == 0 {
        return Err("EOF detectado sin entrada".into());
    }
    let limpio = buffer.trim();

    if limpio.is_empty() {
        return Err("La entrada está vacía o solo tiene espacios".into());
    }
    println!("Limpio");
    Ok(())
}
