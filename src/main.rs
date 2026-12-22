use std::{iter, ops::Index};

fn main() {
    println!("\n==========================================================");
    println!("       Nivel 10: Eliminar libros con Vec::remove()");
    println!("==========================================================\n");

    println!("Vector de libros en bruto:\n");

    let mut libros = vec![
        Libro {
            titulo: String::from("Libro 1"),
            paginas: 101,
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
    ];
    println!("{:#?}", libros);

    let mut libros_titulos: Vec<&String> = Vec::new();
    let mut libros_paginas: Vec<&i32> = Vec::new();
    let mut libros_estado: Vec<&EstadoLibro> = Vec::new();

    for iter_libro in libros.iter() {
        let el_titulo = &iter_libro.titulo;
        libros_titulos.push(el_titulo);
    }
    println!("{:?}", libros_titulos);

    for iter_libro in libros.iter() {
        let las_paginas = &iter_libro.paginas;
        libros_paginas.push(las_paginas);
    }
    println!("{:?}", libros_paginas);

    for iter_libro in libros.iter() {
        let el_estado = &iter_libro.estado;
        libros_estado.push(el_estado);
    }
    println!("{:?}", libros_estado);

    let resultado_bool = eliminar_libro(&mut libros, "Libro 1");

    match resultado_bool {
        true => println!("Se ha eliminado correctamente\n"),
        false => println!("No se ha eliminado ningun titulo\n"),
    }

    println!("{:#?}", libros);
}

#[derive(Debug)]
struct Libro {
    titulo: String,
    paginas: i32,
    estado: EstadoLibro,
}

#[derive(Debug)]
enum EstadoLibro {
    Disponible,
    Prestado,
    Desconocido,
}

fn eliminar_libro(biblioteca: &mut Vec<Libro>, titulo: &str) -> bool {
    for (indice, iter_libro) in biblioteca.iter().enumerate() {
        if iter_libro.titulo == titulo {
            println!("Libro {}:", iter_libro.titulo);
            biblioteca.remove(indice);
            return true;
        }
    }
    false
}
