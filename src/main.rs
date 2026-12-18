fn main() {
    println!("\n==========================================================");
    println!("     Nivel 9: Modificar Libros con Option<&mut Libro>");
    println!("==========================================================\n");

    // println!("Vector de libros en bruto:\n");
    let mut libro_99 = Libro {
        titulo: String::from("Libro 99"),
        paginas: 999,
        estado: EstadoLibro::Disponible,
    };

    let libros = vec![
        Libro {
            titulo: String::from("Libro 1"),
            paginas: 100,
            estado: EstadoLibro::Disponible,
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
        Libro {
            titulo: String::from("Libro 4"),
            paginas: 404,
            estado: EstadoLibro::Disponible,
        },
    ];
    // println!("{:#?}", libros);

    let entrada_titulo_libro = escribir_titulo();

    if validar_existe_libro(&entrada_titulo_libro, &libros) {
        let resultado_del_libro = devolver_libro_mediante_titulo(entrada_titulo_libro, &libros);

        match resultado_del_libro {
            Some(libro) => println!(
                "Se encontro el libro \"{}\" con {} paginas",
                libro.titulo, libro.paginas
            ),
            None => println!("No es un valor valido: \"None\""),
        };
    } else {
        println!("El estado del libro no permite acceder a la información")
    }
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

fn validar_existe_libro(titulo_libro: &String, libros_donde_buscar: &[Libro]) -> bool {
    for libro_buscado in libros_donde_buscar.iter() {
        if titulo_libro == &libro_buscado.titulo {
            return match libro_buscado.estado {
                EstadoLibro::Disponible => true,
                EstadoLibro::Prestado => false,
                EstadoLibro::Desconocido => false,
            };
        }
    }
    false
}

fn escribir_titulo() -> String {
    let mut entrada_titulo = String::new();

    std::io::stdin()
        .read_line(&mut entrada_titulo)
        .expect("La entrada no se ha podido procesar");

    entrada_titulo.trim().to_string()
}

fn devolver_libro_mediante_titulo(
    titulo_del_libro: String,
    biblioteca: &[Libro],
) -> Option<&Libro> {
    for iter_libro in biblioteca {
        if iter_libro.titulo == titulo_del_libro {
            let el_libro = iter_libro;
            return Some(el_libro);
        };
    }
    None
}

fn buscar_libro_mut(biblioteca: &mut [Libro], titulo: &str) -> Option<&mut Libro> {}
