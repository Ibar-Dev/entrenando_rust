// fn main() {
//     println!("    Nivel 7: Aprendiendo como usar Option<T>");
//     println!("==================================================\n");
//     println!("Vector de libros en bruto: \n");

//     let libros = vec![
//         Libro {
//             titulo: String::from("Libro 1"),
//             numero_paginas: 101,
//             estado: EstadoLibro::Disponible,
//         },
//         Libro {
//             titulo: String::from("Libro 2"),
//             numero_paginas: 202,
//             estado: EstadoLibro::Prestado,
//         },
//         Libro {
//             titulo: String::from("Libro 3"),
//             numero_paginas: 303,
//             estado: EstadoLibro::Desconocido,
//         },
//     ];
//     println!("{:#?}\n", libros);

//     for iter_libro in libros.iter() {
//         match iter_libro.resultado_estado_libro() {
//             ResultadoEstadoLibro::Exito(mensaje) => println!("{}", mensaje),
//             ResultadoEstadoLibro::Error(mensaje) => println!("{}", mensaje),
//         }
//         match iter_libro.obtener_paginas() {
//             Some(valor) => println!("Tiene {} paginas\n", valor),
//             None => println!("No hay información disponible\n"),
//         };
//     }
// }

// #[derive(Debug)]
// struct Libro {
//     titulo: String,
//     numero_paginas: u32,
//     estado: EstadoLibro,
// }
// #[derive(Debug)]
// enum EstadoLibro {
//     Disponible,
//     Prestado,
//     Desconocido,
// }

// #[derive(Debug)]
// enum ResultadoEstadoLibro {
//     Exito(String),
//     Error(String),
// }

// impl Libro {
//     fn estado_del_libro(&self) -> bool {
//         match self.estado {
//             EstadoLibro::Disponible => true,
//             EstadoLibro::Prestado => false,
//             EstadoLibro::Desconocido => false,
//         }
//     }

//     fn resultado_estado_libro(&self) -> ResultadoEstadoLibro {
//         println!("Estado del: {}", self.titulo);
//         match self.estado_del_libro() {
//             true => ResultadoEstadoLibro::Exito(String::from("Disponible")),
//             false => ResultadoEstadoLibro::Error(String::from("No Disponible")),
//         }
//     }
//     fn obtener_paginas(&self) -> Option<u32> {
//         match self.estado_del_libro() {
//             true => Some(self.numero_paginas),
//             false => None,
//         }
//     }
// }

// use crate::EstadoLibro::{Desconocido, Disponible, Prestado};
// use std::io::stdin;

// fn main() {
//     println!("\n     Nivel 8: Buscar Libros con Option<&Libro>");
//     println!("==================================================\n");

//     println!("Vector de libros en bruto:\n");

//     let libros: Vec<Libro> = vec![
//         Libro {
//             titulo: String::from("Libro 1"),
//             paginas: 101,
//             estado: Disponible,
//         },
//         Libro {
//             titulo: String::from("Libro 2"),
//             paginas: 202,
//             estado: Prestado,
//         },
//         Libro {
//             titulo: String::from("Libro 3"),
//             paginas: 303,
//             estado: Desconocido,
//         },
//     ];
//     println!("{:#?}", libros);
//     println!("Escriba el libro que quiere buscar");
//     let libro_encontrado = buscar_libro(&libros);
//     match libro_encontrado {
//         Some(libro) => println!("Existe una coincidencia con {:?}", libro.titulo),
//         None => println!("No existe ningua con incidencia con ese libro"),
//     };
// }

// #[derive(Debug)]
// struct Libro {
//     titulo: String,
//     paginas: u32,
//     estado: EstadoLibro,
// }

// #[derive(Debug)]
// enum EstadoLibro {
//     Disponible,
//     Prestado,
//     Desconocido,
// }

// fn buscar_libro(libros: &[Libro]) -> Option<&Libro> {
//     let mut entrada = String::new();
//     stdin()
//         .read_line(&mut entrada)
//         .expect("Error al leer la entrada del libro");

//     let el_titulo_buscado = entrada.trim().to_string().to_lowercase();
//     let mut libro_encontrado: Option<&Libro> = None;

//     for iter_libro in libros.iter() {
//         if iter_libro.titulo.to_lowercase() == el_titulo_buscado {
//             libro_encontrado = Some(iter_libro);
//             break;
//         }
//     }

//     libro_encontrado
// }
