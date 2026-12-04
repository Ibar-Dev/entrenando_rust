/*
La función debe
Recibir una referencia a un vector de libros.
Recorrer los libros.
Mostrar solamente los títulos que tengan más de 5 caracteres.
Mostrar también la cantidad de caracteres de cada título.
*/
fn main() {
    let libros = vec!["Dune", "1984", "Fundacion", "It", "Neuromante", "Solaris"];
    println!("Estos son los libros {:?}", libros);
    for libro in libros.iter() {
        if libro.len() > 5 {
            println!("{libro} tiene más de 5 caracteres");
            println!("{libro} tiene {} caracteres", libro.len());
        }
    }
}

// pub mostrar_libros_largos(libro:&str){

//     if l

// }
