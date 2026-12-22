fn main() {
    println!("\n==========================================================");
    println!("         Nivel 11: Buscar libros con .position()");
    println!("==========================================================\n");

    println!("Vector de libros:\n");

    let libros = vec![
        Libro {
            titulo: String::from("Libro 1"),
            paginas: 101,
            estado: EstadoLibro::Dispone,
        },
        Libro {
            titulo: String::from("Libro 2"),
            paginas: 202,
            estado: EstadoLibro::Prestado,
        },
        Libro {
            titulo: String::from("Libro 3"),
            paginas: 303,
            estado: EstadoLibro::Desconocido,
        },
    ];

    for (indice_iter_libro, iter_libro) in libros.iter().enumerate() {
        println!(
            "Position: {} - Titulo: {} - Páginas: {} - Estado: {:?}",
            indice_iter_libro, iter_libro.titulo, iter_libro.paginas, iter_libro.estado
        )
    }
}

#[derive(Debug)]
struct Libro {
    titulo: String,
    paginas: i16,
    estado: EstadoLibro,
}

#[derive(Debug)]
enum EstadoLibro {
    Dispone,
    Prestado,
    Desconocido,
}
