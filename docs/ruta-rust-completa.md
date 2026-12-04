# Ruta de ejercicios de Rust: Ownership y Borrowing

> **Nivel actual:** funciones, propiedad y prestamos.
>
> **Objetivo:** dominar `Copy`, `Move`, ownership, borrowing, referencias inmutables, referencias mutables, `String`, `&str` y el uso de estos conceptos en funciones y colecciones antes de avanzar a lifetimes y conceptos superiores.

---

## Reglas de trabajo

Para cada ejercicio:

1. Lee el enunciado completo antes de programar.
2. Intenta predecir que ocurrira antes de ejecutar el codigo.
3. Comprueba el codigo con:

```bash
cargo check
```

4. Lee los errores completos del compilador.
5. Intenta explicar con tus propias palabras por que Rust acepta o rechaza el codigo.
6. Cuando compile, ejecuta:

```bash
cargo run
```

7. Al terminar cada bloque:

```bash
cargo clippy
cargo fmt --check
```

### Norma principal

No uses `clone()` simplemente para hacer desaparecer un problema de ownership. Solo usalo cuando el ejercicio lo permita expresamente y puedas justificar por que realmente quieres duplicar el dato.

---

# Bloque 1 - Ownership basico

## Ejercicio 1 - Dos numeros

### Enunciado

Crea un programa que:

1. Declare una variable entera con cualquier valor.
2. Asigne su valor a una segunda variable.
3. Muestre ambas variables por consola.

Antes de ejecutar el programa, predice si la primera variable seguira siendo valida despues de crear la segunda.
serva el mensaje del compilador.

No corrijas inmediatamente el error. Primero explica por que Rust considera que una de las variables ha dejado de ser valida.

### Restricciones

- No utilizar `clone()`.
- No cambiar `String` por un literal para evitar el problema.

### Objetivo

Comprender un movimiento de propiedad (`move`).

### Pista

`String` no se comporta igual que `i32`. Preguntate donde se almacenan los datos de un `String` y quien es responsable de liberarlos.

---

## Ejercicio 3 - Transferencia de propiedad a una funcion

### Enunciado

Crea una funcion llamada `mostrar_nombre`.

La funcion debe recibir un `String` y mostrar su contenido por consola.

Desde `main`:

1. Crea un `String` con un nombre.
2. Pasalo a `mostrar_nombre`.
3. Cuando termine la llamada, intenta utilizar nuevamente la variable original desde `main`.
4. Analiza el resultado del compilador.

### Objetivo

Comprender que ocurre con ownership cuando un valor se pasa a una funcion por valor.

### Restricciones

- No utilizar `clone()`.
- En esta ocasion no utilices referencias.

### Pista

Sigue mentalmente al propietario del `String` en tres momentos: antes de llamar a la funcion, dentro de la funcion y despues de que termine.

---

## Ejercicio 4 - Recuperar la propiedad

### Enunciado

Partiendo de la idea del ejercicio anterior, diseña un programa en el que:

1. `main` cree un `String`.
2. Una funcion reciba su propiedad.
3. La funcion muestre el contenido.
4. La propiedad vuelva posteriormente a `main`.
5. `main` pueda volver a utilizar el mismo `String`.

### Restricciones

- No utilizar `clone()`.
- No utilizar referencias.
- La funcion debe recibir realmente la propiedad del valor.

### Objetivo

Comprender que una funcion tambien puede transferir ownership a traves de su valor de retorno.

### Pista

Una variable puede perder la propiedad y posteriormente recibir un valor como resultado de una funcion.

---

# Bloque 2 - Borrowing

## Ejercicio 5 - Prestar el nombre

### Enunciado

Crea una funcion que muestre un nombre por consola.

El `String` original debe pertenecer a `main` y debe seguir pudiendo utilizarse despues de llamar a la funcion.

### Restricciones

- No utilizar `clone()`.
- La funcion no puede convertirse en propietaria del `String`.
- La funcion no puede devolver el `String`.

### Objetivo

Realizar un prestamo inmutable.

### Pista

Una funcion no siempre necesita poseer un dato para poder leerlo.

---

## Ejercicio 6 - Calcular longitud

### Enunciado

Crea una funcion que calcule la longitud de un texto sin convertirse en propietaria del mismo.

El programa debe:

1. Crear un texto en `main`.
2. Permitir que una funcion calcule su longitud.
3. Recuperar de la funcion la longitud calculada.
4. Imprimir desde `main` tanto el texto original como su longitud.

### Restricciones

- No utilizar `clone()`.
- La funcion no puede consumir el texto.

### Objetivo

Practicar un prestamo de solo lectura y un valor de retorno independiente.

### Pista

La funcion necesita inspeccionar el texto, pero no necesita poseerlo ni modificarlo.

---

## Ejercicio 7 - Multiples lectores

### Enunciado

Crea un `String` que contenga el texto `Rust`.

Crea tres referencias diferentes al mismo valor y utiliza las tres para imprimirlo.

Al finalizar, utiliza tambien la variable propietaria.

### Objetivo

Comprender cuantos prestamos inmutables puede tener un dato simultaneamente.

### Preguntas

- ¿Cuantas referencias inmutables puedes mantener?
- ¿Por que este escenario resulta seguro?
- ¿Sigue conservando la propiedad la variable original?

### Pista

Ninguna de las referencias intenta modificar el dato.

---

# Bloque 3 - String, &String y &str

## Ejercicio 8 - Un saludo flexible

### Enunciado

Diseña una funcion llamada `saludar` que pueda trabajar con texto sin tomar su propiedad.

La misma funcion debe poder utilizarse con:

- Un `String` creado dinamicamente.
- Un literal de texto escrito directamente en el programa.

No debes crear dos versiones diferentes de `saludar`.

### Objetivo

Comprender cuando `&str` proporciona una interfaz mas flexible que recibir un `String` concreto.

### Restricciones

- No tomar ownership del `String`.
- No utilizar `clone()`.

### Pista

Compara conceptualmente `String`, `&String` y `&str`. Preguntate que necesita realmente la funcion: poseer, modificar o simplemente leer una secuencia de texto.

---

## Ejercicio 9 - Buscador de palabras

### Enunciado

Implementa una funcion llamada `contiene_palabra`.

Debe recibir:

- Un texto.
- Una palabra que quieras buscar.

Debe devolver un booleano indicando si la palabra aparece en el texto.

Ejemplo conceptual:

```text
Texto: Estoy aprendiendo Rust
Palabra: Rust
Resultado: true
```

### Restricciones

- La funcion no puede tomar ownership de ninguno de los textos.
- Los valores originales deben seguir disponibles despues de llamar a la funcion.
- No utilizar `clone()`.

### Objetivo

Practicar multiples prestamos inmutables como parametros de una funcion.

### Pista

La funcion unicamente necesita una vista de los caracteres que forman cada texto.

---

## Ejercicio 10 - Comparador de textos

### Enunciado

Crea una funcion que reciba dos textos y determine cual tiene mayor longitud.

Por ahora, la funcion **no debe devolver ninguno de los textos**.

Puede devolver algun dato sencillo que permita a `main` conocer el resultado de la comparacion.

Los dos textos originales deben seguir siendo utilizables despues de llamar a la funcion.

### Objetivo

Practicar borrowing con varios parametros y separar el resultado del dato prestado.

### Pista

No necesitas transferir ownership para consultar la longitud de un texto.

---

# Bloque 4 - Mutable borrowing

## Ejercicio 11 - Añadir una exclamacion

### Enunciado

Crea en `main` un `String` cuyo contenido inicial sea:

```text
Rust
```

Crea una funcion que modifique ese mismo valor para que finalmente sea:

```text
Rust!
```

El `String` debe seguir siendo propiedad de `main`.

### Restricciones

- No utilizar `clone()`.
- La funcion no puede devolver un nuevo `String` para sustituir al anterior.
- Debe modificarse el valor original.

### Objetivo

Practicar referencias mutables.

### Pista

Un prestamo inmutable permite observar. Para modificar el original necesitas otro tipo de prestamo.

---

## Ejercicio 12 - Construir una frase

### Enunciado

Parte del siguiente texto conceptual:

```text
Estoy aprendiendo
```

Diseña dos funciones independientes.

La primera debe transformar el contenido en:

```text
Estoy aprendiendo Rust
```

La segunda debe conseguir finalmente:

```text
Estoy aprendiendo Rust!
```

Las dos funciones deben trabajar sobre el mismo `String` creado en `main`.

### Restricciones

- Debe existir un unico propietario del `String`.
- No utilizar `clone()`.
- Las funciones no pueden devolver un nuevo `String` como sustituto.

### Objetivo

Encadenar prestamos mutables sin transferir ownership.

### Pista

Los prestamos mutables de las dos funciones no tienen por que existir simultaneamente.

---

## Ejercicio 13 - Dos escritores

### Enunciado

Crea un `String` mutable y trata de mantener simultaneamente dos referencias mutables hacia ese mismo valor.

Utiliza ambas referencias para intentar modificar el texto.

La primera version de este ejercicio esta diseñada para provocar un error de compilacion.

Tu trabajo consiste en:

1. Leer el error del compilador.
2. Explicar por que Rust considera peligroso mantener esos dos prestamos.
3. Reorganizar el programa para realizar ambas modificaciones de forma valida.

### Restricciones

- No utilizar `clone()`.
- Las dos modificaciones deben terminar afectando al mismo `String`.

### Objetivo

Comprender una de las reglas fundamentales del borrowing mutable.

### Pista

Piensa que ocurriria si dos partes independientes del programa pudieran escribir simultaneamente en la misma region de memoria.

---

# Bloque 5 - Lectura y escritura sobre un mismo dato

## Ejercicio 14 - El lector y el escritor

### Enunciado

Crea un `String` mutable.

A continuacion:

1. Crea una referencia inmutable al texto.
2. Crea tambien una referencia mutable al mismo texto.
3. Intenta utilizar posteriormente las dos referencias.

Construye primero una version que provoque el conflicto de borrowing.

Despues reorganiza **cuando se utiliza cada referencia** hasta obtener un programa valido.

### Restricciones

- No utilizar `clone()`.
- No crear un segundo `String`.
- En tu primer intento de correccion, evita introducir bloques `{}` solamente para forzar que una referencia desaparezca.

### Objetivo

Entender durante cuanto tiempo considera Rust que un prestamo esta siendo utilizado.

### Pista

Observa especialmente la ultima linea en la que utilizas cada referencia.

---

## Ejercicio 15 - Analizador de texto

### Enunciado

Crea un programa cuyo texto inicial sea conceptualmente:

```text
Estoy aprendiendo Rust
```

Diseña funciones independientes capaces de:

1. Mostrar el texto.
2. Calcular su longitud.
3. Comprobar si contiene una palabra concreta.
4. Añadir contenido al final.

Las tres primeras operaciones solo necesitan leer.

La ultima debe modificar el texto original.

### Restricciones

- Debe existir un unico `String` propietario.
- No utilizar `clone()`.
- Las operaciones de lectura no pueden tomar ownership.
- La operacion de escritura debe modificar el original.

### Objetivo

Combinar prestamos inmutables y mutables en un pequeño programa real.

### Pista

Antes de escribir cada funcion clasificala como una de estas operaciones: consume, lee o modifica.

---

# Bloque 6 - Ownership con colecciones

## Ejercicio 16 - Vector perdido

### Enunciado

Crea un vector de numeros enteros.

Transfiere despues el vector a una segunda variable e intenta seguir utilizando la primera variable.

Antes de ejecutar `cargo check`, predice que ocurrira.

### Objetivo

Comprobar que ownership no es un concepto exclusivo de `String`.

### Preguntas

- ¿Quien es propietario de los elementos despues de la asignacion?
- ¿Que ocurre con la primera variable?
- ¿Se parece este comportamiento al de `String`?

### Pista

Piensa en los datos que un `Vec` mantiene fuera de la pila y quien debe encargarse de liberarlos.

---

## Ejercicio 17 - Leer numeros

### Enunciado

Crea un vector con estos valores:

```text
10, 20, 30, 40, 50
```

Diseña una funcion capaz de mostrar sus elementos sin apropiarse del vector.

Despues de ejecutar la funcion, `main` debe poder seguir utilizando el vector original.

### Restricciones

- No utilizar `clone()`.
- No devolver el vector desde la funcion.
- La funcion solo necesita leer.

### Objetivo

Aplicar borrowing a una coleccion.

### Pista

La solucion conceptual es muy parecida a prestar un `String` de solo lectura.

---

## Ejercicio 18 - Añadir numeros

### Enunciado

Crea un vector que inicialmente contenga:

```text
10, 20, 30
```

Diseña una funcion que reciba acceso al vector existente y añada el numero `40`.

Al volver a `main`, el mismo vector debera contener:

```text
10, 20, 30, 40
```

### Restricciones

- La funcion no devuelve otro vector.
- No utilizar `clone()`.
- El propietario continua estando en `main`.

### Objetivo

Aplicar mutable borrowing a colecciones.

### Pista

La funcion necesita escribir en un dato del que no es propietaria.

---

# Bloque 7 - Diseñar el ownership por tu cuenta

## Ejercicio 19 - Datos de usuario

### Enunciado

Crea tres valores de texto con esta informacion:

```text
Nombre: Ibar
Ciudad: Madrid
Lenguaje: Rust
```

Diseña una funcion que produzca por consola una frase equivalente a:

```text
Ibar vive en Madrid y esta aprendiendo Rust.
```

Despues de llamar a la funcion, los tres valores originales deben seguir pudiendose utilizar en `main`.

### Restricciones

- Tu decides completamente los tipos de los parametros.
- No utilizar `clone()` para conservar los valores.

### Objetivo

Empezar a diseñar APIs teniendo en cuenta ownership en lugar de limitarte a corregir errores del compilador.

### Pista

Antes de elegir cada parametro preguntate: ¿la funcion necesita poseer este dato, modificarlo o solamente leerlo?

---

## Ejercicio 20 - Username

### Enunciado

Crea un `String` que inicialmente contenga:

```text
ibar
```

Diseña una funcion que modifique el valor original para obtener:

```text
ibar_dev
```

Despues de ejecutar la funcion, `main` debe imprimir el `String` modificado.

### Restricciones

- Diseña tu mismo la firma completa.
- No devolver un `String` nuevo como sustituto.
- No utilizar `clone()`.

### Objetivo

Decidir por tu cuenta cuando una API necesita mutable borrowing.

### Pista

El propietario no necesita cambiar, pero el dato que posee si.

---

# Bloque 8 - Reto integrador

## Ejercicio 21 - Gestor de tareas

### Enunciado

Construye un pequeño gestor de tareas que funcione completamente en memoria.

El programa debe mantener una coleccion de tareas de texto. Por ejemplo:

```text
Aprender ownership
Practicar borrowing
Practicar funciones
```

Debes diseñar funciones que permitan:

1. Añadir una tarea.
2. Mostrar todas las tareas.
3. Contar cuantas tareas existen.
4. Comprobar si existe una tarea concreta.
5. Eliminar la ultima tarea.
6. Volver a mostrar las tareas despues de modificar la coleccion.

### Requisitos de ownership

- La coleccion debe tener un propietario claramente definido.
- Las funciones que solo consulten datos no deben tomar ownership de la coleccion.
- Las funciones que modifiquen la coleccion tampoco deben convertirse obligatoriamente en sus propietarias.
- Decide conscientemente que ocurre con cada nueva tarea al añadirla.

### Restricciones

- No utilizar `clone()` como mecanismo para evitar problemas de ownership.
- Tu debes diseñar todas las firmas.
- No introduzcas variables globales.

### Objetivo

Combinar en un unico programa:

- Ownership.
- Move semantics.
- Borrowing.
- Mutable borrowing.
- `String`.
- Referencias de texto.
- `Vec`.
- Funciones.

### Pista

Para cada parametro, hazte estas preguntas en orden:

1. ¿La funcion necesita quedarse con el dato?
2. Si no, ¿necesita modificarlo?
3. Si tampoco, ¿solo necesita leerlo?

---

# Bloque 9 - Desafios de consolidacion

## Ejercicio 22 - Biblioteca personal

### Enunciado

Crea una coleccion que almacene titulos de libros.

Implementa operaciones para:

- Añadir libros.
- Listarlos.
- Saber cuantos hay.
- Buscar un titulo.
- Eliminar el ultimo libro.

El programa debe realizar varias operaciones consecutivas sobre la misma coleccion.

### Restricciones

- No utilizar `clone()` para resolver ownership.
- Diseña todas las firmas.
- Las consultas no deben modificar la coleccion.

### Objetivo

Repetir los conceptos del gestor de tareas con un dominio diferente para comprobar que entiendes el patron y no has memorizado una solucion concreta.

---

## Ejercicio 23 - Transformador de mensajes

### Enunciado

Parte de un mensaje almacenado dinamicamente.

Crea diversas operaciones que permitan:

- Consultar su longitud.
- Comprobar si contiene una palabra.
- Añadir un sufijo.
- Añadir un prefijo.
- Mostrar el resultado.

El mismo mensaje debe sobrevivir a todas las operaciones.

### Restricciones

- Un unico propietario para el mensaje principal.
- No utilizar `clone()`.
- Tu decides que operaciones necesitan acceso mutable.

### Objetivo

Dominar la alternancia entre borrowing inmutable y mutable.

---

## Ejercicio 24 - Inventario simple

### Enunciado

Crea un inventario en memoria compuesto inicialmente por varios nombres de productos.

Diseña operaciones para:

- Mostrar el inventario.
- Buscar un producto.
- Añadir un producto.
- Eliminar el ultimo producto.
- Consultar el numero total de productos.

Realiza una secuencia en la que haya consultas antes y despues de las modificaciones.

### Restricciones

- No utilizar `clone()` para solucionar errores del borrow checker.
- Mantener un unico propietario de la coleccion principal.
- Diseñar todas las firmas sin una plantilla proporcionada.

### Objetivo

Consolidar el diseño de funciones con ownership y borrowing.

---

# Bloque 10 - Preparacion para el siguiente nivel

## Ejercicio 25 - Elegir entre mover, prestar o modificar

### Enunciado

Crea cinco funciones diferentes sobre datos de texto con estos comportamientos:

1. Una funcion que solo muestra un texto.
2. Una funcion que calcula informacion sobre el texto.
3. Una funcion que modifica el texto original.
4. Una funcion que recibe un texto que ya no sera necesario en el llamador.
5. Una funcion que construye y devuelve un texto nuevo.

No existe una unica implementacion posible. El objetivo esta en elegir deliberadamente como debe recibir los datos cada funcion.

### Entrega adicional

Añade encima de cada funcion un comentario breve explicando por que elegiste esa forma de recibir el parametro.

### Restricciones

- No utilizar `clone()` salvo que puedas argumentar por escrito que realmente necesitas dos propietarios con datos independientes.

### Objetivo

Demostrar que ya no eliges entre `String`, referencias y referencias mutables por ensayo y error.

---

# Criterios para considerar dominado este nivel

Antes de avanzar, deberias poder explicar sin consultar documentacion:

- Que significa que una variable sea propietaria de un valor.
- Que ocurre al mover un `String`.
- Por que muchos tipos simples pueden copiarse sin invalidar la variable original.
- Que diferencia existe entre pasar un dato por valor y prestarlo.
- Cuando utilizar un prestamo inmutable.
- Cuando utilizar un prestamo mutable.
- Por que Rust limita los prestamos mutables simultaneos.
- Por que no puedes mezclar libremente lectura y escritura sobre el mismo dato.
- Que diferencia conceptual existe entre `String` y una vista prestada de texto.
- Como aplicar las mismas reglas a un `Vec`.
- Como diseñar una funcion preguntandote primero si necesita poseer, modificar o leer un dato.

Tambien deberias ser capaz de resolver los bloques finales utilizando principalmente el compilador como guia, sin recurrir a `clone()` para silenciar errores.

---

# Siguiente nivel

Cuando controles estos ejercicios, la siguiente ruta recomendada es:

1. `struct`.
2. Metodos con `impl`.
3. Ownership dentro de estructuras.
4. `enum`.
5. `Option<T>`.
6. `Result<T, E>`.
7. `match` y `if let`.
8. Manejo de errores.
9. Traits basicos.
10. Lifetimes cuando aparezca una necesidad real de relacionar referencias.

No avances simplemente por haber terminado los ejercicios. Avanza cuando puedas justificar tus decisiones sobre ownership sin depender de probar tipos al azar hasta que el compilador acepte el codigo.
