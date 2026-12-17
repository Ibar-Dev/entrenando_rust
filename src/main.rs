fn main() {
    println!("\n     Nivel 9: Modificar Libros con Option<&mut Libro>");
    println!("========================================================\n");

    println!("Vector de libros en bruto:\n");

    let libros = vec![Libro {
        titulo: String::from("Libro 1"),
        paginas: 100,
        estado: EstadoLibro::Disponible,
    }];
    println!("{:#?}", libros);
}

#[derive(Debug)]
struct Libro {
    titulo: String,
    paginas: u16,
    estado: EstadoLibro,
}

#[derive(Debug)]
enum EstadoLibro {
    Disponible,
    Prestado,
    Desconocido,
}
