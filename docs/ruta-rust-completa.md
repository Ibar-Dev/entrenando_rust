# Prácticas de Rust

Este documento contiene las prácticas que debo completar durante mi aprendizaje de Rust.

---

# Práctica 001 - Filtrar Libros por Longitud del Título

## Resumen Rápido

```text
✅ Recibir &Vec<Libro> o &[Libro]

✅ Recorrer los libros con for

✅ Comprobar:
   titulo.len() > 5

✅ Mostrar:
   - Título
   - Cantidad de caracteres

✅ Mantener un contador

✅ Mostrar total al final

❌ No usar filter()
❌ No usar map()
❌ No usar collect()
❌ No usar iteradores avanzados
```

---

## Objetivo

Implementar una función que reciba una colección de libros y muestre únicamente aquellos cuyo título tenga más de 5 caracteres.

---

## Requisitos Funcionales

La función debe:

- Recibir una referencia a un vector de libros.
- Recorrer todos los libros.
- Mostrar únicamente los libros cuyo título tenga más de 5 caracteres.
- Mostrar para cada libro:
  - El título.
  - La cantidad de caracteres del título.
- Mostrar al finalizar:
  - El total de libros encontrados.

---

## Ejemplo de Salida

```text
Título: Rust Programming
Caracteres: 16

Título: El Quijote
Caracteres: 10

Total de libros encontrados: 2
```

---

## Restricciones

### Obligatorio

- Usar una referencia al vector:
  - `&Vec<Libro>`
  - o `&[Libro]`
- Usar un bucle `for`.
- Usar `len()`.
- Mantener un contador de resultados encontrados.

### No permitido

- `filter()`
- `map()`
- `collect()`
- Iteradores avanzados

---

## Conceptos que estoy practicando

### Referencias

```rust
&Vec<T>
```

o

```rust
&[T]
```

---

### Vectores

```rust
Vec<Libro>
```

---

### Bucles

```rust
for libro in libros {
    // ...
}
```

---

### Condicionales

```rust
if condicion {
    // ...
}
```

---

### Longitud de Strings

```rust
titulo.len()
```

---

### Contadores

```rust
let mut contador = 0;
```

---

### Acceso a campos de un struct

```rust
libro.titulo
```

---

## Definición de Éxito

La práctica se considera completada cuando:

- El código compila correctamente.
- La colección se recibe por referencia.
- Se utiliza un bucle `for`.
- Sólo se muestran títulos con más de 5 caracteres.
- Se muestra correctamente la longitud de cada título.
- Se contabilizan los resultados encontrados.
- Se muestra el total final.
- No se utiliza ninguna herramienta prohibida.

---

## Nivel de Dificultad

| Aspecto        | Valor                                             |
| -------------- | ------------------------------------------------- |
| Nivel          | Básico                                            |
| Dificultad     | ★☆☆☆☆                                             |
| Complejidad    | Baja                                              |
| Tema principal | Recorrido de colecciones                          |
| Objetivo       | Practicar referencias, structs y control de flujo |

---

## Qué debería aprender al terminar

Al completar esta práctica debería ser capaz de:

- Recibir datos mediante referencias.
- Recorrer vectores.
- Filtrar elementos usando lógica manual.
- Acceder a campos de un struct.
- Utilizar condicionales.
- Utilizar contadores.
- Construir funciones sencillas para procesar colecciones.

---

## Estado

- [ ] Pendiente
- [ ] En progreso
- [ ] Completada

Fecha de realización: \***\*\_\_\_\*\***

/\*\*
La función debe:

Recibir una referencia a un vector de libros.
Recorrer todos los libros.
Contar cuántos libros tienen más de 10 caracteres.
Devolver ese número.
No usar variables globales.
No modificar el vector recibido.
\*/

# ================================================================

# ================================================================

Nivel 1: Acumuladores
Hasta ahora has contado.

Ahora debes aprender a acumular información.

Por ejemplo:
/\*\*
La función debe:

Recibir una referencia a un vector de números.
Calcular la suma total.
Devolver el resultado.
\*/

Resultado esperado:

[10, 20, 30, 40]

Suma = 100

# ================================================================

# ================================================================

Nivel 2: Buscar el máximo

Después de sumar:

/\*_
Recibir un vector de números.
Encontrar el número más grande.
Devolverlo.
_/

Ejemplo:
[5, 18, 3, 42, 11]

Resultado: 42

# ================================================================

# ================================================================

Toca dar el siguiente salto:

struct Libro {
titulo: String,
paginas: u32,
}
Requisitos

/\*\*
La estructura debe llamarse Libro.

Campos:

- titulo (String)
- paginas (u32)

En main():

- Crear 3 libros.
- Guardarlos en un Vec<Libro>.
- Recorrer el vector.
- Mostrar únicamente los libros que tengan más de 300 páginas.
- Mostrar título y páginas.

Restricciones:

- No usar índices.
- Usar .iter().
- No usar clone().
- No usar variables globales.
  \*/

# ================================================================

# ================================================================

Fase 1: impl y métodos (Prioridad máxima)

Aprende:

struct Libro {
titulo: String,
paginas: u32,
}

impl Libro {
fn mostrar(&self) {
println!("{} - {}", self.titulo, self.paginas);
}
}

Conceptos:

✅ impl
✅ self
✅ &self
✅ métodos

Hasta ahora haces:

mostrar_libros_mas_trescientos(&libro);

Después harás:

libro.mostrar();

Esto es Rust real.

# ================================================================

# ================================================================

Nivel 1: Enum

Hasta ahora has aprendido:

- struct = datos
- impl = comportamiento

Ahora debes aprender a representar estados posibles.

Por ejemplo:

enum EstadoLibro {
Disponible,
Prestado,
Perdido,
}

Objetivo:

Comprender que un enum define un conjunto cerrado de variantes posibles.

Resultado esperado:

Disponible
Prestado
Perdido

# ================================================================

# ================================================================

Nivel 2: Enum dentro de Struct

Después de crear el enum:

/\*\*
La estructura Libro debe tener:

- titulo (String)
- paginas (u32)
- estado (EstadoLibro)

En main():

- Crear 3 libros.
- Cada libro debe tener un estado diferente.
- Guardarlos en un Vec<Libro>.

\*/

Ejemplo:

Libro 1 -> Disponible
Libro 2 -> Prestado
Libro 3 -> Perdido

# ================================================================

# ================================================================

Nivel 3: Match

Ahora debes aprender a inspeccionar variantes.

Por ejemplo:

/\*\*
Crear una función que:

- Reciba una referencia a Libro.
- Utilice match sobre libro.estado.
- Muestre el estado del libro.
  \*/

Resultado esperado:

El libro Dune está Disponible.
El libro Narnia está Prestado.
El libro Eragon está Perdido.

Restricciones:

❌ No usar if
❌ No usar strings para comparar estados
✅ Usar match

# ================================================================

# ================================================================

Nivel 4: Métodos + Match

Ahora combina impl con enum.

Por ejemplo:

impl Libro {
fn mostrar_estado(&self) {
...
}
}

/\*\*
El método debe:

- Utilizar match.
- Mostrar título.
- Mostrar estado.
  \*/

Ejemplo:

Dune -> Disponible
Narnia -> Prestado
Eragon -> Perdido

# ================================================================

# ================================================================

Nivel 5: Enum con Datos

Ahora debes aprender que las variantes pueden guardar información.

Por ejemplo:

enum ResultadoPrestamo {
Exito(String),
Error(String),
}

Crear varios resultados:

Exito("Libro prestado")
Error("No hay ejemplares")

Usar match para mostrarlos.

Objetivo:
Libro: Libro 1
✅ Está disponible

Libro: Libro 2
✅ Ha sido prestado

Libro: Libro 3
❌ No está disponible

Extra:
Prepararte para entender Option<T> y Result<T, E>.

# ================================================================

# ================================================================

Nivel 6: Métodos que Devuelven bool

Hasta ahora has aprendido:

- struct = datos
- enum = estados posibles
- impl = comportamiento
- match = inspeccionar variantes
- enum con datos

Ahora debes aprender que un método puede devolver
un valor simple.

Por ejemplo:

impl Libro {
fn esta_disponible(&self) -> bool {
...
}
}

Objetivo:

Crear un método:

esta_disponible()

que devuelva:

true

cuando el libro esté disponible.

y

false

para cualquier otro estado.

Requisitos

/\*\*
Mantener:

- struct Libro
- enum EstadoLibro
- enum ResultadoPrestamo
- método mostrar_libro()

Crear:

- método esta_disponible()

El método debe:

- utilizar match
- devolver bool
  \*/

Ejemplo

Libro 1 -> Disponible
Libro 2 -> Prestado
Libro 3 -> Desconocido

Resultado esperado

Libro: Libro 1
✅ Disponible

Libro: Libro 2
❌ No disponible

Libro: Libro 3
❌ No disponible

Libros disponibles:

Libro 1

Restricciones

❌ No usar filter()

❌ No usar map()

❌ No usar collect()

❌ No usar índices

❌ No usar if dentro de esta_disponible()

✅ Utilizar match

✅ Utilizar .iter()

✅ Devolver bool

Conceptos que estoy practicando

✅ impl

✅ métodos

✅ bool

✅ match

✅ enum

✅ Vec<Libro>

✅ referencias con &self

Definición de Éxito

La práctica se considera completada cuando:

- El código compila.
- esta_disponible() devuelve bool.
- Se utiliza match.
- Sólo se muestran los libros disponibles.
- No se utilizan herramientas prohibidas.

Extra

Prepararte para entender:

Option<T>

porque ambos conceptos responden a la misma pregunta:

"¿Existe algo o no existe?"

# ================================================================

# ================================================================

Filtrar Libros Disponibles

Resumen Rápido

✅ Mantener la struct Libro

✅ Mantener la enum EstadoLibro

✅ Mantener la enum ResultadoPrestamo

✅ Mantener el método mostrar_libro()

✅ Crear el método esta_disponible()

✅ Devolver bool

✅ Utilizar match

✅ Recorrer un Vec<Libro>

✅ Mostrar únicamente los libros disponibles

❌ No usar if dentro del método esta_disponible()

❌ No modificar el vector

❌ No usar índices

---

Objetivo

Implementar un método que permita saber si un libro está disponible.

Posteriormente recorrer una colección de libros y mostrar únicamente aquellos que estén disponibles.

---

# ================================================================

# ================================================================

Nivel 7: Option<T>

Aprender:
enum Option<T> {
Some(T),
None,
}

Objetivo:
Comprender que Option se utiliza cuando un valor
puede existir o no existir.

Por ejemplo:
Some(300)

significa:
"Hay un valor"
y
None

significa:
"No hay valor"

Requisitos
/\*\*
Mantener:

- struct Libro
- enum EstadoLibro

Añadir:

- paginas (u32)

Crear un método:
obtener_paginas()

El método debe devolver:
Option<u32>

Si el libro está disponible:
Some(numero_paginas)
Si el libro NO está disponible:
None
\*/

Ejemplo
Libro 1 -> Disponible -> Some(300)
Libro 2 -> Prestado -> None
Libro 3 -> Desconocido -> None

Resultado esperado
Libro: Libro 1
✅ Tiene 300 páginas

Libro: Libro 2
❌ No hay información disponible

Libro: Libro 3
❌ No hay información disponible

Restricciones
✅ Utilizar Option
✅ Utilizar Some(...)
✅ Utilizar None
✅ Utilizar match
✅ Utilizar métodos
❌ No usar unwrap()
❌ No usar if let
❌ No buscar libros todavía

Conceptos que estoy practicando
✅ Option<T>
✅ Some(T)
✅ None
✅ match
✅ métodos
✅ retorno de valores
✅ enum estándar de Rust

Definición de Éxito

La práctica se considera completada cuando:

- El código compila.
- El método devuelve Option<u32>.
- Se utiliza Some(...).
- Se utiliza None.
- Se utiliza match para procesar el resultado.
- No se utilizan herramientas prohibidas.

Extra
Prepararte para entender búsquedas.

Más adelante harás:
Some(&Libro)
o
None
pero todavía no.

# ================================================================

# ================================================================

Nivel 8: Buscar Libros con Option<&Libro>

Aprender:

Option<&Libro>

Objetivo:

Comprender cómo devolver una referencia a un libro existente sin copiarlo.

Requisitos:

Mantener:

- struct Libro
- enum EstadoLibro
- Vec<Libro>

Crear una función:

buscar_libro()

La función debe:

- Recibir una referencia a una colección de libros.
- Recibir un título que buscar.
- Recorrer los libros con for.
- Comparar los títulos.
- Devolver Some(&Libro) si encuentra el libro.
- Devolver None si no lo encuentra.

Resultado esperado:

Buscando: Libro 2

Libro encontrado: Libro 2

Si no existe:

Buscando: Libro 8

Libro no encontrado

Restricciones:

✅ Utilizar Option<&Libro>.
✅ Utilizar match.
✅ Utilizar for.
❌ No utilizar clone().
❌ No utilizar unwrap().
❌ No utilizar filter() ni find().

# ================================================================

# ================================================================

Nivel 9: Modificar Libros con Option<&mut Libro>

Aprender:
Option<&mut Libro>
Objetivo:

Modificar un libro existente mediante una referencia mutable.

Requisitos:

- Mantener struct Libro, enum EstadoLibro y Vec<Libro>.

- Crear buscar_libro_mut().
  Recibir &mut [Libro] y un título.
- Buscar utilizando for.
- Devolver Some(&mut Libro) o None.
- Desde main(), utilizar match.
- Si existe, cambiar su estado a Prestado.
- Mostrar el vector actualizado.

Restricciones:
✅ Utilizar Option<&mut Libro>, for y match.
❌ No utilizar clone(), unwrap(), filter() ni find().

Resultado esperado:
Libro encontrado: Libro 2
Estado actualizado: Prestado

Novedad: Utilizar &mut Libro para modificar un libro sin copiarlo.

# ================================================================

# ================================================================

Nivel 10: Eliminar libros con Vec::remove()
Aprender
Vec::remove().
Índices de un vector.
Modificación de un Vec<Libro>.
Objetivo
Buscar un libro por su título, obtener su índice y eliminarlo de la biblioteca.

Requisitos
Mantener struct Libro, enum EstadoLibro y Vec<Libro>.
Crear una función llamada eliminar_libro().
Recibir:
biblioteca: &mut Vec<Libro>: vector que puedes modificar.
titulo: &str: título del libro que quieres eliminar.

Recorrer la biblioteca utilizando for.
Comparar el título recibido con el título de cada libro.
Si encuentras el libro, obtener su índice y eliminarlo utilizando remove().
Devolver:
true si el libro fue eliminado.
false si el libro no existe.
Desde main(), mostrar el resultado y la biblioteca actualizada.
Restricciones
✅ Utilizar for, remove() y bool.

❌ No utilizar clone(), unwrap(), retain(), filter() ni position().

Resultado esperado
INPUT:
Libro 2

OUTPUT:
Libro eliminado: Libro 2

Biblioteca actualizada:
Libro 1
Libro 3
Libro 4

Si no existe:

Libro no encontrado
Pista de código
La función tendrá esta estructura:

fn eliminar_libro(biblioteca: &mut Vec<Libro>, titulo: &str) -> bool {
// Tu implementación
}
Concepto nuevo: remove()

biblioteca.remove(1);

Esta instrucción elimina el elemento situado en el índice 1, es decir, el segundo elemento del vector.

Recuerda que los índices comienzan en 0.

Importante:

remove() elimina por índice, no por título.
Debes encontrar primero el índice del libro que buscas.
remove() modifica el vector original y devuelve el elemento eliminado.

# ================================================================

# ================================================================

Nivel 11: Buscar libros con .position()

Objetivo: Aprender a encontrar la posición de un libro sin utilizar un bucle for explícito.

Hasta ahora utilizabas:

for (indice, libro) in biblioteca.iter().enumerate() {
if libro.titulo == titulo {
// Encontrado
}
}

Rust ofrece otra manera de hacerlo:

.iter().position()

1. ¿Qué hace .position()?

Busca el primer elemento que cumple una condición y devuelve su posición.

Su resultado es:

Option<usize>

Por ejemplo:

Some(0) significa que encontró el elemento en la posición 0.
Some(2) significa que lo encontró en la posición 2.
None significa que no encontró ningún elemento. 2. Tu ejercicio

Implementa esta función:

fn buscar_posicion(biblioteca: &[Libro], titulo: &str) -> Option<usize> {
// Tu código
}

Requisitos:

Recibir una biblioteca y un título.
Utilizar .iter().position() para buscar el libro.
Devolver Some(indice) si existe.
Devolver None si no existe.
No utilizar for, while ni unwrap(). 3. Entrada y salida esperadas

Utiliza tu biblioteca actual de tres libros.

Prueba 1:

Entrada:

buscar_posicion(&libros, "Libro 2")

Salida:

Some(1)

Prueba 2:

Entrada:

buscar_posicion(&libros, "Libro 99")

Salida:

None

4. Una pista

La estructura que necesitas es:

biblioteca.iter().position(|libro| {
// Condición que debe cumplir el libro
})

|libro| representa cada elemento que .position() examina.

La condición debe producir un bool.

Tu misión: completar únicamente buscar_posicion().

No necesitas modificar tus estructuras Libro ni EstadoLibro.

Cuando me pases tu intento, evaluaré qué porcentaje del nivel 11 has conseguido, sin exigirte mejoras innecesarias.

# ================================================================

# ================================================================
