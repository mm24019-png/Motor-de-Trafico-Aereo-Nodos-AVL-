// Motor de Tráfico Aéreo — Árbol AVL

// #[derive(Debug, Clone)] genera automáticamente los traits Debug
// (para imprimir con {:?}) y Clone (para copiar el struct).
#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32, // Clave principal del árbol
}

struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Box<Nodo>>, // Subárbol izquierdo (altitudes menores)
    derecho: Option<Box<Nodo>>,   // Subárbol derecho  (altitudes mayores)
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo {
            vuelo,
            izquierdo: None,
            derecho: None,
            altura: 1, // Un nodo hoja siempre tiene altura 1
        }
    }
}

// FASE 1 — CONCEPTO DE Box<Nodo>
// Un struct NO puede contener un campo del mismo tipo directamente
// porque el compilador no puede calcular su tamaño en compile-time
// (sería infinitamente recursivo: Nodo contiene Nodo contiene Nodo…).
// Box<Nodo> es un puntero inteligente que almacena el Nodo en el HEAP;
// el puntero mismo tiene tamaño fijo (8 bytes en 64-bit), por lo que
// el compilador sí puede calcular el tamaño de Nodo correctamente.
// Option<Box<Nodo>> añade la posibilidad de que el hijo no exista (None).

// ============================================================
// UTILIDADES DE BALANCEO (NO MODIFICAR — código base)
// ============================================================

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// ── ROTACIÓN SIMPLE DERECHA ──────────────────────────────────
//
//       y                 x
//      / \               / \
//     x   T3   →→→     T1   y
//    / \                   / \
//   T1  T2               T2  T3
//
// Option::take() extrae el valor del Option dejándolo en None.
// Esto transfiere la PROPIEDAD (ownership) del Box<Nodo> al
// nuevo dueño sin violar las reglas del borrow checker:
// no hay dos dueños simultáneos ni referencias colgantes.
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    // El hijo izquierdo sube
    let mut x = y.izquierdo.take().expect("Error de radar");
    // Reacomodar subárbol
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y); // y pasa a ser hijo derecho
    actualizar_altura(&mut x);
    x // x es la nueva raíz
}

// ── ROTACIÓN SIMPLE IZQUIERDA ────────────────────────────────
//
//   x                     y
//  / \                   / \
// T1   y      →→→       x   T3
//     / \              / \
//    T2  T3           T1  T2
//
// Mismo patrón de ownership que rotar_derecha pero en espejo.
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Error de radar");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// FUNCIÓN DE INSERCIÓN (código base — NO MODIFICAR)
fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    // Guardamos la altitud antes de mover "vuelo"
    let altitud = vuelo.altitud;

    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(n) => n,
    };

    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), vuelo));
    } else if altitud > nodo.vuelo.altitud {
        nodo.derecho = Some(insertar(nodo.derecho.take(), vuelo));
    } else {
        return nodo; // Altitud duplicada
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso Izquierda-Izquierda → Rotación simple derecha
    if balance > 1 && altitud < nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        return rotar_derecha(nodo);
    }

    // Caso Derecha-Derecha → Rotación simple izquierda
    if balance < -1 && altitud > nodo.derecho.as_ref().unwrap().vuelo.altitud {
        return rotar_izquierda(nodo);
    }

    // Caso Izquierda-Derecha → Rotación doble
    if balance > 1 && altitud > nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }

    // Caso Derecha-Izquierda → Rotación doble
    if balance < -1 && altitud < nodo.derecho.as_ref().unwrap().vuelo.altitud {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}

// FASE 2 — BÚSQUEDA DE VUELO (solo lectura, O(log n))
// Recibe una referencia inmutable al Option raíz y la altitud buscada.
// Devuelve Option<&Vuelo>: referencia al vuelo si existe, None si no.
// Al usar solo &, garantizamos que el radar NO puede modificar los datos.
fn buscar_vuelo(nodo: &Option<Box<Nodo>>, altitud: u32) -> Option<&Vuelo> {
    // as_ref() toma prestado el Box sin moverlo
    match nodo.as_ref() {
        None => None, // Árbol vacío o altitud no encontrada
        Some(n) => {
            if altitud == n.vuelo.altitud {
                Some(&n.vuelo) // Encontrado: devolvemos referencia
            } else if altitud < n.vuelo.altitud {
                buscar_vuelo(&n.izquierdo, altitud) // Bajar izquierda
            } else {
                buscar_vuelo(&n.derecho, altitud) // Bajar derecha
            }
        }
    }
}
// FASE 3 — ELIMINACIÓN DE VUELO (aterrizaje)

// Recibe ownership del nodo raíz y la altitud a eliminar.
// Devuelve la nueva raíz (que puede ser None si el árbol queda vacío).
// Tras eliminar, recalcula alturas y re-balancea con rotaciones AVL.
fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None, // Altitud no existe en el árbol
        Some(n) => n,
    };

    if altitud < nodo.vuelo.altitud {
        // --- Caso 1: el nodo a eliminar está en el subárbol izquierdo
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud);
    } else if altitud > nodo.vuelo.altitud {
        // --- Caso 2: el nodo a eliminar está en el subárbol derecho
        nodo.derecho = eliminar_vuelo(nodo.derecho.take(), altitud);
    } else {
        // --- Caso 3: ESTE es el nodo a eliminar ---

        // Sub-caso A: sin hijo derecho → el izquierdo sube
        if nodo.derecho.is_none() {
            return nodo.izquierdo.take();
        }
        // Sub-caso B: sin hijo izquierdo → el derecho sube
        if nodo.izquierdo.is_none() {
            return nodo.derecho.take();
        }

        // Sub-caso C: DOS hijos → usar el PREDECESOR IN-ORDER
        // (mayor valor del subárbol izquierdo) para sustituir este nodo.
        // Esto mantiene la propiedad de búsqueda del árbol.
        let predecesor = encontrar_maximo(&nodo.izquierdo).clone();

        // Reemplazamos el vuelo del nodo actual con el predecesor
        nodo.vuelo = predecesor.clone();

        // Eliminamos el predecesor del subárbol izquierdo
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), predecesor.altitud);
    }

    // ── Re-balanceo post-eliminación ──────────────────────────
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Izquierda pesada (balance > 1)
    if balance > 1 {
        if obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
            // Izquierda-Izquierda → rotación simple derecha
            return Some(rotar_derecha(nodo));
        } else {
            // Izquierda-Derecha → rotación doble
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }
    // Derecha pesada (balance < -1)
    if balance < -1 {
        if obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
            // Derecha-Derecha → rotación simple izquierda
            return Some(rotar_izquierda(nodo));
        } else {
            // Derecha-Izquierda → rotación doble
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

fn encontrar_maximo(nodo: &Option<Box<Nodo>>) -> &Vuelo {
    let n = nodo.as_ref().expect("Sub-árbol vacío en encontrar_maximo");
    if n.derecho.is_none() {
        &n.vuelo
    } else {
        encontrar_maximo(&n.derecho)
    }
}

// FASE 4 — ALERTA DE COLISIÓN
// Opción A: contar vuelos en un rango de altitud [min, max]
// Recorre el árbol aprovechando el orden BST para podar ramas
// que quedan completamente fuera del rango → eficiencia O(log n + k).
fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> usize {
    match nodo.as_ref() {
        None => 0,
        Some(n) => {
            let alt = n.vuelo.altitud;
            let mut conteo = 0;

            // Solo exploramos izquierda si puede haber valores >= min
            if alt > min {
                conteo += vuelos_en_rango(&n.izquierdo, min, max);
            }
            // Solo exploramos derecha si puede haber valores <= max
            if alt < max {
                conteo += vuelos_en_rango(&n.derecho, min, max);
            }
            // Contamos este nodo si está dentro del rango
            if alt >= min && alt <= max {
                conteo += 1;
            }

            conteo
        }
    }
}

// UTILIDAD: Recorrido In-Order para visualizar el árbol ordenado

fn inorden(nodo: &Option<Box<Nodo>>) {
    if let Some(n) = nodo.as_ref() {
        inorden(&n.izquierdo);
        println!("  [{}] {} pies", n.vuelo.id, n.vuelo.altitud);
        inorden(&n.derecho);
    }
}

// MAIN — Demostración del sistema

fn main() {
    // Inserción de vuelos
    // Secuencia: [5000, 3000, 2000, 4000, 3500, 6000]
    // PRUEBA DE ESCRITORIO:
    //  1. Insert 5000 → raíz: 5000  (sin rotación)
    //  2. Insert 3000 → 3000 queda izquierda de 5000  (sin rotación)
    //  3. Insert 2000 → balance(5000)=2 → Caso II (rotación simple derecha)
    //                   resultado: raíz=3000, izq=2000, der=5000
    //  4. Insert 4000 → 4000 queda izquierda de 5000  (sin rotación)
    //  5. Insert 3500 → balance(5000)=-2... no; balance(3000)=-2
    //                   3500 > 3000 y 3500 < 5000 → Caso ID (rotación doble)
    //                   rotación izquierda sobre 4000, luego derecha sobre 5000
    //                   resultado: raíz=3000, izq=2000, der=4000(izq=3500,der=5000)
    //  6. Insert 6000 → 6000 entra derecho de 5000; balance(4000)=-2
    //                   Caso DD → rotación simple izquierda sobre 4000
    //                   resultado final (in-order): 2000 3000 3500 4000 5000 6000

    let mut radar: Option<Box<Nodo>> = None;

    let datos = vec![
        ("AV123", 5000),
        ("UA456", 3000),
        ("IB101", 2000),
        ("AF999", 4000),
        ("TA222", 3500),
        ("AM777", 6000),
    ];

    for (id, alt) in datos {
        let v = Vuelo {
            id: id.to_string(),
            altitud: alt,
        };
        radar = Some(insertar(radar.take(), v));
    }

    println!("╔══════════════════════════════════════╗");
    println!("║   RADAR DE CONTROL AÉREO (AVL)       ║");
    println!("╚══════════════════════════════════════╝");

    println!("\n── Vuelos activos (in-order) ──");
    inorden(&radar);

    // ── FASE 2: Búsqueda
    println!("\n── Búsqueda de vuelos ──");
    let altitudes_buscar = [5000u32, 2000u32, 7000u32];//busca varios vuelos a la vez
    for alt in &altitudes_buscar {
        match buscar_vuelo(&radar, *alt) {
            Some(v) => println!("  Encontrado: [{}] a {} pies", v.id, v.altitud),
            None => println!("  Altitud {} pies: vuelo no encontrado.", alt),
        }
    }

    // ── FASE 4: Alerta de proximidad
    println!("\n── Alerta de colisión: rango 3000–4000 pies ──");
    let cantidad = vuelos_en_rango(&radar, 3000, 4000);
    println!("  {} vuelo(s) en zona de peligro.", cantidad);

    // ── FASE 3: Eliminación (aterrizaje)
    println!("\n── Aterrizaje de UA456 (3000 pies) ──");
    radar = eliminar_vuelo(radar.take(), 3000);
    println!("  Árbol después del aterrizaje (in-order):");
    inorden(&radar);

    println!("\n── Aterrizaje de AM777 (6000 pies) ──");
    radar = eliminar_vuelo(radar.take(), 6000);
    println!("  Árbol después del aterrizaje (in-order):");
    inorden(&radar);

    println!("\n── Verificación final ──");
    println!("  Altura raíz: {}", obtener_altura(&radar));
    println!(
        "  Balance raíz: {}",
        radar.as_ref().map_or(0, |n| obtener_balance(n))
    );
}
