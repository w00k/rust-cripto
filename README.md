# rust-cripto

Aplicación de línea de comandos (CLI) escrita en Rust para generar valores **criptográficamente seguros** directamente desde el generador de entropía del sistema operativo (`OsRng` / `getrandom`):

- **`bytes`**: secuencias de bytes aleatorios en formato hexadecimal, Base64, Base64 URL-safe o binario crudo.
- **`int`**: números enteros aleatorios con tipo configurable (`u8`..`u128`, `i8`..`i128`) y límites inclusivos (`--min` / `--max`).
- **`uuid`**: identificadores únicos UUID en versión `v4` (aleatorio) o `v7` (ordenable por marca de tiempo).

---

## Requisitos

- [Rust y Cargo](https://www.rust-lang.org/tools/install) (edición 2024).

## Compilación e instalación

### Ejecutar con Cargo (sin instalar)

```bash
cargo run -- --help
```

### Compilar binario optimizado (`release`)

```bash
cargo build --release
```

El binario compilado queda disponible en `./target/release/rust-cripto`.

### Instalar globalmente en tu `$PATH`

```bash
cargo install --path .
```

Una vez instalado, podés invocarlo directamente como `rust-cripto` desde cualquier directorio.

---

## Manual de uso

### Sintaxis general

```bash
rust-cripto [OPCIONES GLOBALES] <COMANDO> [OPCIONES DEL COMANDO]
```

### Opciones globales

| Opción | Descripción | Por defecto |
| --- | --- | --- |
| `-c, --count <N>` | Cantidad de valores a generar (entero `>= 1`). Puede colocarse antes o después del subcomando. | `1` |
| `-h, --help` | Muestra la ayuda general o la ayuda de un subcomando. | — |
| `-V, --version` | Muestra la versión de la aplicación. | — |

---

### 1. Subcomando `bytes`

Genera secuencias de bytes criptográficamente seguros.

```bash
rust-cripto bytes [LENGTH] [OPCIONES]
```

| Parámetro / Opción | Descripción | Por defecto |
| --- | --- | --- |
| `LENGTH` | Cantidad de bytes aleatorios a generar (`>= 1`). | `32` |
| `-f, --format <FORMATO>` | Formato de salida: `hex`, `hex-upper`, `base64`, `base64-url`, `raw`. | `hex` |

#### Formatos disponibles

- `hex`: hexadecimal en minúsculas (2 caracteres por byte).
- `hex-upper`: hexadecimal en mayúsculas.
- `base64`: Base64 estándar con padding (`=`).
- `base64-url`: Base64 seguro para URLs sin padding.
- `raw`: escribe los bytes binarios directamente a `stdout` sin saltos de línea (ideal para redirigir a un archivo o pipe).

#### Ejemplos

```bash
# Generar 32 bytes (256 bits) en hexadecimal minúsculas
rust-cripto bytes

# Generar un token de 16 bytes en hexadecimal mayúsculas
rust-cripto bytes 16 --format hex-upper

# Generar una clave de 32 bytes en Base64
rust-cripto bytes 32 -f base64

# Generar 3 tokens seguros para URL de 24 bytes cada uno
rust-cripto bytes 24 -f base64-url -c 3

# Guardar una clave binaria de 32 bytes directamente en un archivo
rust-cripto bytes 32 -f raw > clave.bin
```

---

### 2. Subcomando `int`

Genera números enteros aleatorios uniformes dentro de un rango inclusivo `[min, max]`.

```bash
rust-cripto int [OPCIONES]
```

| Opción | Descripción | Por defecto |
| --- | --- | --- |
| `-t, --type <TIPO>` | Tipo numérico: `u8`, `u16`, `u32`, `u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`. | `u64` (o `i64` si algún límite es negativo) |
| `--min <VALOR>` | Límite inferior inclusivo. | Mínimo del tipo elegido |
| `--max <VALOR>` | Límite superior inclusivo. | Máximo del tipo elegido |

> **Nota sobre límites negativos:** si omitís `--type` pero pasás un valor negativo en `--min` o `--max` (por ejemplo `--min -50 --max 50`), la herramienta infiere automáticamente `i64`.

#### Ejemplos

```bash
# Entero aleatorio u64 en todo su rango
rust-cripto int

# Entero entre 1 y 100 (ambos inclusive)
rust-cripto int --min 1 --max 100

# Generar 5 números entre -50 y 50
rust-cripto int --min -50 --max 50 -c 5

# Generar un byte numérico sin signo (0..=255)
rust-cripto int --type u8

# Generar un entero de 128 bits con signo en un rango específico
rust-cripto int -t i128 --min -1000000 --max 1000000
```

---

### 3. Subcomando `uuid`

Genera identificadores UUID conforme a RFC 9562.

```bash
rust-cripto uuid [OPCIONES]
```

| Opción | Descripción | Por defecto |
| --- | --- | --- |
| `-v, --version <VERSIÓN>` | Versión de UUID: `v4` (aleatorio) o `v7` (ordenable por tiempo + entropía aleatoria). | `v4` |
| `-f, --format <FORMATO>` | Formato de salida: `hyphenated`, `simple`, `urn`. | `hyphenated` |
| `-u, --upper` | Imprime la parte hexadecimal del UUID en mayúsculas. | `false` |

#### Formatos disponibles

- `hyphenated`: `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` (36 caracteres).
- `simple`: `xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx` (32 caracteres sin guiones).
- `urn`: `urn:uuid:xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`.

#### Ejemplos

```bash
# Generar un UUID v4 estándar
rust-cripto uuid

# Generar 5 UUID v7 ordenables cronológicamente
rust-cripto uuid --version v7 -c 5

# Generar un UUID v4 sin guiones en mayúsculas
rust-cripto uuid -v v4 --format simple --upper

# Generar un UUID v7 en formato URN
rust-cripto uuid -v v7 -f urn
```

---

### Códigos de salida

- `0`: ejecución exitosa.
- Distinto de `0`: argumentos inválidos (por ejemplo `--min` mayor que `--max`, valor fuera de rango para el tipo numérico, longitud `0`) o fallo de E/S / entropía. Los mensajes de error se imprimen en `stderr`.

---

## Arquitectura del proyecto

El código está organizado por capas y responsabilidades:

```text
rust-cripto/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs                  # Punto de entrada mínimo: invoca rust_cripto::app::run()
│   ├── lib.rs                   # Exportación de capas del crate
│   ├── error.rs                 # Tipo de error centralizado (AppError)
│   ├── cli/                     # Capa de interfaz CLI (parsing con clap)
│   │   ├── mod.rs
│   │   ├── bytes.rs
│   │   ├── int.rs
│   │   └── uuid.rs
│   ├── app/                     # Capa de aplicación y orquestación
│   │   ├── mod.rs               # run() y dispatch()
│   │   └── handlers/            # Un handler independiente por subcomando
│   │       ├── mod.rs
│   │       ├── bytes.rs
│   │       ├── int.rs
│   │       └── uuid.rs
│   └── domain/                  # Capa de dominio (lógica criptográfica pura)
│       ├── mod.rs
│       ├── bytes.rs
│       ├── int.rs
│       └── uuid.rs
└── tests/
    └── cli_integration.rs       # Tests de integración ejecutando el binario real
```

---

## Pruebas y verificación

```bash
# Ejecutar todos los tests (unitarios + integración)
cargo test

# Ejecutar solo tests unitarios de la librería
cargo test --lib

# Ejecutar solo los tests de integración del CLI
cargo test --test cli_integration

# Ejecutar el linter Clippy
cargo clippy --all-targets
```
