Primer ejercicio de diagnóstico

No necesitas investigar en el libro. Quiero comprobar lo que puedes hacer ahora.

Objetivo

Crea una función llamada mostrar_libros_largos.

La función debe
Recibir una referencia a un vector de libros.
Recorrer los libros.
Mostrar solamente los títulos que tengan más de 5 caracteres.
Mostrar también la cantidad de caracteres de cada título.
Datos que debe usar main
Rust
let libros = vec![
"Dune",
"1984",
"Fundacion",
"It",
"Neuromante",
"Solaris",
];
Resultado aproximado
Plain Text
Fundacion -> 9 caracteres
Neuromante -> 10 caracteres
Solaris -> 7 caracteres
Esqueleto
Rust
fn mostrar_libros_largos(/_ completa esta parte _/) {
// Recorre los libros.
// Comprueba la longitud.
// Muestra los que tengan más de 5 caracteres.
}

 
fn main() {
let libros = vec![
"Dune",
"1984",
"Fundacion",
"It",
"Neuromante",
"Solaris",
];

 
// Llama aquí a mostrar_libros_largos.
}

No busco perfección. Escribe tu solución tal como creas que debe hacerse. Con ella comprobaré Vec, referencias, funciones, parámetros, bucles y condiciones, y después te daré solamente el siguiente bloque que necesites.
