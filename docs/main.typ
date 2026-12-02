#import "@preview/fletcher:0.5.8" as fletcher: diagram, node, edge
#import "@preview/chronos:0.3.0"
#import "sourcecraft/src/lib.typ": source-diagram
//#import "@preview/sourcecraft:0.1.0"as sourcecraft: source-diagram

/*****************************************
 *              PAGE CONFIG              *
 *****************************************/
#set document(
  title: "Simulación de desalojo de edificios",
  author: ("César Moreno Cabello", "Jose Luis Parrilla Fuentes"),
)
#set page(paper: "a4", margin: 2.5cm, numbering: "1")
#set text(lang: "es", size: 12pt)
#set par(justify: true, leading: 0.65em)
#set heading(numbering: "1.1")
// Separación alrededor de figuras (imágenes y diagramas)
#show figure: set block(above: 1em, below: 2.2em)
// Separación entre el cuerpo de la figura y su pie
#show figure: set figure.caption(separator: [. ])
#set figure(gap: 1em)
// Pies de figura: tipografía con serifa y más pequeña
#show figure.caption: set text(font: "Liberation Serif", size: 10pt)
// Separación entre elementos de la lista
#set list(spacing: 1em)
// Separación de las tablas con el texto
#show table: set block(above: 1.2em, below: 1.2em)
#show heading: set block(above: 2.2em, below: 1em)
// Bloques de código algo más pequeños
#show raw: set text(size: 9pt)

#let verde = rgb("#006B3F")
#let gris = rgb("#555555")

// Parte III: cita con lo que decía antes y línea «Afecta a» con enlaces
#let antes(body) = quote(block: true, attribution: [modelado inicial], body)
#show quote.where(block: true): it => block(
  width: 100%,
  inset: (left: 1em, y: 0.2em),
  stroke: (left: 2pt + gris),
  above: 1em,
  below: 1em,
)[
  #set text(size: 10.5pt, fill: gris.darken(30%))
  #it.body
  #if it.attribution != none [ \ #text(size: 9pt)[— #it.attribution]]
]
#let afecta(..refs) = block(above: 0.9em)[
  #text(size: 10pt, fill: gris)[_Afecta a:_ #refs.pos().join(", ")]
]

/*************************************
 *              PORTADA              *
 *************************************/
#page(numbering: none, margin: (x: 2.5cm, y: 2.5cm))[
  #set par(justify: false)
  // Banda superior
  #place(top + left, dx: -2.5cm, dy: -2.5cm, rect(width: 100% + 5cm, height: 1.2cm, fill: verde))

  #v(1.5cm)
  #align(center)[
    #image("resources/UJA_logo.png", width: 50%)
    #v(-3.5em)
    #text(size: 15pt, fill: gris, top-edge: "bounds")[Simulación]
  ]

  #v(1fr)

  #align(center)[
    #line(length: 40%, stroke: 1.5pt + verde)
    #v(0.8em)
    #text(size: 30pt, weight: "bold")[Simulación de desalojo \ de edificios]
    #v(0.6em)
    #text(size: 14pt, fill: gris, style: "italic")[Documentación técnica del proyecto]
    #v(0.8em)
    #line(length: 40%, stroke: 1.5pt + verde)
  ]

  #v(1fr)

  #align(center)[
    #text(size: 11pt, weight: "bold", fill: verde, tracking: 0.1em)[AUTORES]
    #v(0.8em)
    #grid(
      columns: (1fr, 1fr),
      column-gutter: 1cm,
      align: center,
      [
        #text(size: 13pt, weight: "bold")[César Moreno Cabello] \
        #text(size: 10pt, fill: gris)[cmc00150\@red.ujaen.es]
      ],
      [
        #text(size: 13pt, weight: "bold")[Jose Luis Parrilla Fuentes] \
        #text(size: 10pt, fill: gris)[jlpf0006\@red.ujaen.es]
      ],
    )
    #v(0.6em)
  ]

  #v(1.5cm)

  #align(center)[
    #text(size: 10pt, fill: gris)[
      Repositorio: \
      #link("https://github.com/ParriCode/simulacion_desalojo_edificios/tree/desarrollo")[
        #text(fill: verde)[github.com/ParriCode/simulacion_desalojo_edificios]
      ] \
      #datetime.today().display("[day]/[month]/[year]")
    ]
  ]

  #place(bottom + left, dx: -2.5cm, dy: 2.5cm, rect(width: 100% + 5cm, height: 0.6cm, fill: verde))
]

#counter(page).update(1)

/************************************
 *              Índice              *
 ************************************/
#outline(title: "Índice", indent: auto)
#pagebreak()

/*************************************
 *              Páginas              *
 *************************************/
= Parte I: Modelo
== Introducción a la propuesta <sec-intro>
Nuestro objetivo es simular un escenario donde un edificio ha de ser desalojado debido a una emergencia. Intentando ser lo más fiel a la realidad posible.

Para lograr esto nos basamos en información de varios estudios:
- @kuligowski2015stairs Investigadores (el NIST, en EE. UU.) que grabaron con cámaras simulacros de evacuación en edificios de distintas alturas, hasta 62 plantas, 14 edificios. Midieron cuánto tardaba cada persona en empezar a bajar por la escalera, a qué velocidad bajaba y cuántas personas había a la vez en cada tramo. @kuligowski2015stairs[Resumen ejecutivo, Tabla 4, sec. 4.1.5, 4.3 y 4.4]. De aquí tomamos la velocidad en escalera (tabla 5), la forma de la distribución del retardo (tabla 18) y la velocidad en planta (ecuaciones 1 y 25).
- @kuligowski2010incendio Análisis de una evacuación de un incendio real en 2008 en un edificio de oficinas de 32 plantas con unas 4.400 personas. Usaron cuestionarios anónimos en papel. Se devolvieron más de 670 y analizaron una muestra de 375 @kuligowski2010incendio[p. 5 y 6]. La espera hasta empezar a bajar fue de 10,4 minutos de media (de 1 a 45 min) @kuligowski2010incendio[Tabla 1, p. 6]. Se mantiene como contexto: ya no fija ningún parámetro del modelo.
- @averill2005ocupantes Son diapositivas de una conferencia sobre el 11-S (no sobre el atentado de 1993). Se basan en 225 entrevistas en persona, 803 telefónicas y 6 grupos de discusión, sobre unos 15.400 supervivientes @averill2005ocupantes[diap. «Collection of First Person Accounts» y «Building Population»]. De aquí salen los porcentajes de acciones previas a la evacuación @averill2005ocupantes[diap. 25].
- @galea2012wtc Estudio del 11-S en el WTC realizado en el Reino Unido. De aquí sale el tiempo de respuesta en función de las tareas previas @galea2012wtc[tabla V, p. 513].
- @sagun2013salidas Estudio sobre qué salida elige la gente al evacuar. Observaron simulacros en tres oficinas abiertas (41, 97 y 86 participantes) con vídeo, contadores y cuestionarios @sagun2013salidas[sec. 3.2.1]. La puerta principal concentró el 92 %, 51 % y 70 % de los evacuados @sagun2013salidas[sec. 4.1.4 y Figura 7]. Su tabla 1 da la probabilidad de elegir la salida principal según la distancia relativa a cada salida @sagun2013salidas[tabla 1, p. 455]. Con simulaciones en EXODUS, que todos usen la puerta principal alarga la evacuación en torno a un 20 % @sagun2013salidas[sec. 4.3 y Tabla 4]; no lo interpretamos como un retardo de la puerta (ver suposiciones).
- @rinne2010vtt Recogida y análisis de datos de situaciones de evacuación. De aquí sale el flujo mediano de una puerta, 1,03 personas por segundo y metro de ancho @rinne2010vtt[sec. 4.5, p. 28].

== Decisiones y consideraciones
=== Suposiciones <sec-suposiciones>
#enum(numbering: "a)", spacing: 1.5em,
  [*COMPORTAMIENTO EN GRUPO*: No vamos a modelar un sistema de físicas ni las rachas de salida. El estudio @kuligowski2015stairs[sec. 5.4.2 y Apéndice E] observó que las personas no salen por las escaleras de forma uniforme, sino en rachas, porque se influencian entre sí. Lo simplificamos: cada puerta es un servidor de capacidad 1 con un tiempo de paso constante (ver más abajo)],
  [*CHOQUES Y ADELANTAMIENTO*: Aunque el estudio midió el agrupamiento, no tuvo en cuenta choques y adelantamientos que puedan alterar este flujo de salida @kuligowski2015stairs[sec. 2.2.5 y 6.5], por lo que en este modelo tampoco se tendrá en cuenta.],
  [*INDIVIDUALIDAD*: Características como la edad, el peso y el cansancio aunque el documento aporta cierta información @kuligowski2015stairs[Resumen ejecutivo], no son características que sean imprescindibles para el tiempo final.

  Así como tampoco vamos a tener en cuenta factores de personalidad (personas ayudando a otra) y efectos personales encima.],
  [*Características de la escalera*: No vamos a modelar la forma de la escalera ya que en el propio estudio no se observó un efecto significativo del ancho o altura entre escalones sobre los resultados. @kuligowski2015stairs[Resumen ejecutivo y sec. 6.4]. Solo interviene la longitud de escalera por planta $ell$, derivada de la altura $h$ del edificio, y la velocidad individual medida, que ya incluye el atasco medio dentro de la escalera.],
  [*CAMINO DESDE LAS HABITACIONES HASTA LAS ESCALERAS*: Aunque este ámbito no se haya tenido en cuenta directamente en el estudio @kuligowski2015stairs[Resumen ejecutivo], podemos ayudarnos de cierta información proporcionada para tomar decisiones realistas:
    - Consideramos que cada planta tiene la misma cantidad de personas (simulando una oficina).
    - *Estructura*: cada planta es un grafo. Un nodo es una habitación o un pasillo, con su área $A$. Una conexión es una puerta o un paso, con su longitud $L$ en metros (0 m si es una puerta). Es una hipótesis de diseño: no hemos encontrado planos públicos con resultados de evacuación, y el propio NIST valida su simulación sin geometría interior @kuligowski2015stairs[p. 118, pie de la figura 31].
    - *Reparto inicial*: las personas aparecen solo en habitaciones, con probabilidad $1 / N_h$ en cada una ($N_h$ = habitaciones de la planta). Es una uniforme discreta (Tema 3, diap. 20).
    - *Camino*: cada persona sigue el camino más corto (algoritmo de Dijkstra) hasta la salida elegida; su longitud es la suma de las longitudes de las conexiones. Nos apoyamos en que la multitud ante la puerta, las señales y los obstáculos no resultaron significativos @sagun2013salidas[sec. 4.2, pp. 454-455]; sus datos son de oficinas de una o dos plantas con ocupantes que conocían el edificio.
    - *Velocidad*: a mayor densidad de gente la velocidad se reduce @kuligowski2015stairs[ec. 1, p. 34 y ec. 25, p. 111]. Es $v = "1,2"$ m/s si $D <= "0,54"$ pers/m² y $v = "1,4" (1 - "0,266" D)$ si $D > "0,54"$, con $D$ = personas en el nodo / área del nodo. La curva es continua en $D = "0,54"$. El valor 1,4 m/s (velocidad libre en pasillos del SFPE Handbook) está pendiente de verificar.
    - *Elección de salida*: la probabilidad de elegir la principal (conocida por todos) depende de $R = d_E / d_P$, el cociente entre la distancia a la salida de emergencia y la distancia a la principal: $p_"princ" = 1 / (1 + e^(-("1,18" + "2,45" ln R)))$. Se ajusta a las medias de la tabla 1 de Sagun (39, 74 y 95 % para $R = 1/2$, $1$ y $2$) @sagun2013salidas[tabla 1, p. 455]. *La deducción de esta fórmula la ha generado una IA*, para tener valores fuera de ese rango; reproduce 37, 77 y 95 %.
    - *Sin penalización en la principal*: el +20 % de @sagun2013salidas[sec. 4.3 y Tabla 4] es un efecto del reparto desequilibrado entre salidas, no un retardo de la puerta. La hipótesis es que en nuestro modelo salga de la distancia recorrida y de la cola de la puerta.
    - *Reacción*: cada persona tarda un tiempo en reaccionar. Según el estudio del WTC del 11-S @averill2005ocupantes[diap. 25, «Activities Before Evacuation»] el 46 % cogió sus cosas, el 16 % llamó por teléfono y el 6 % apagó el ordenador (también el 70 % habló con otros, el 30 % ayudó a otros y el 23 % buscó a alguien, que omitimos al no modelar la interacción). Según Galea et al. @galea2012wtc[tabla V y sec. «Response times», p. 513], sin ninguna tarea previa el tiempo de respuesta fue de 1,8 min, y cada tarea de acción añade ≈ 0,97 min (unos 58 s).

      *En resumen* (TL;DR), como hemos dicho que omitimos la interacción por grupos nos quedamos con que cada persona al sonar una alarma tiene un: *46% de coger sus cosas, 16% de llamar a alguien y 6% de apagar el ordenador. Son acciones no excluyentes (tres Bernoulli independientes, $K$ = nº de acciones) y el retardo es una Gamma de media $108 + 58 K$ s* (ver tabla de distribuciones).]
)

=== Sucesos, eventos y flujo de datos <sec-sucesos>

Se ha elegido un enfoque *orientado a procesos*: se describe el recorrido de una persona cualquiera por el edificio, y después se traduce a sucesos (tabla de sucesos de esta sección) para poder implementarlo tanto en Simio como en un lenguaje orientado a eventos.

*Descripción verbal de las acciones del sistema.* El sistema es un edificio de oficinas de $N_f$ plantas con $N_p$ personas por planta, con dos salidas: la *principal* (conocida por todos) y la de *emergencia*. Cada una tiene su escalera y su puerta a la calle. Cada planta es un grafo de habitaciones y pasillos (ver suposiciones).

+ En $t = 0$ suena la alarma. Todas las personas están en su puesto, en una habitación de su planta elegida de forma uniforme.
+ Cada persona realiza antes de moverse hasta 3 acciones previas (coger sus cosas, llamar por teléfono, apagar el ordenador). Su retardo se sortea de una Gamma cuya media es un valor base más un coste fijo por cada acción realizada.
+ Terminado el retardo, elige salida: la principal con probabilidad $p_"princ"$ (función logística de la distancia relativa a ambas salidas) y la de emergencia con el resto.
+ Recorre el camino más corto hasta la entrada de la escalera de la salida elegida, nodo a nodo. En cada nodo su velocidad baja si hay mucha densidad de gente.
+ Baja las escaleras hasta la planta baja a una velocidad Normal truncada, observada en los simulacros. No se modelan choques ni adelantamientos.
+ Llega a la puerta de su salida. Si está ocupada se pone en la cola de esa puerta (FIFO). Cruzar la puerta ocupa a la persona un tiempo constante $s = 1 / ("1,03" dot W)$; las dos puertas se comportan igual.
+ Al cruzar la puerta, la persona abandona el sistema y se anota su tiempo de salida.

La simulación termina cuando ha salido el 95 % de las personas (ver condición de finalización en la descripción del modelo).

*Tabla de sucesos.* Hay seis tipos de sucesos. Los planificados ocurren en un instante calculado de antemano; los condicionales dependen del estado del sistema.

#figure(
  table(
    columns: (auto, auto, 1fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Suceso*], [*Tipo*], [*Condición de activación*], [*Acciones (datos que lee y escribe)*]),
    [Inicio de la simulación], [Planificado], [Reloj $= 0$.],
    [Crea las $N_f dot N_p$ personas. Para cada una sortea y escribe en sus atributos: planta, habitación, $K$ y retardo $R_i$. Pone a cero contadores y colas, y deja cada puerta libre. Programa un Fin de reacción en $R_i$ para cada persona.],
    [Fin de reacción], [Planificado], [Reloj $= R_i$ de la persona $i$.],
    [Calcula por Dijkstra la distancia a cada salida y la ruta (lee el grafo), obtiene $R$ y $p_"princ"$ y sortea la salida. Escribe salida elegida, ruta y tiempo de bajada de escalera $t_"esc,i"$. Programa la primera Llegada a nodo.],
    [Llegada a nodo], [Planificado], [Reloj $=$ instante en que $i$ llega al siguiente nodo de su ruta.],
    [Actualiza el número de personas del nodo que deja y del que ocupa (da la densidad $D$). Lee el área $A$ del nodo y la longitud $L$ de la siguiente conexión, y calcula $v(D)$. Programa la siguiente Llegada a nodo en reloj $+ L / v$; si el siguiente tramo es la escalera, programa la Llegada a la puerta en reloj $+ t_"esc,i"$.],
    [Llegada a la puerta], [Planificado], [Reloj $=$ fin del último tramo de la ruta (tras la escalera).],
    [Escribe el instante de llegada $t_"ll,i"$. Si la puerta está libre y la cola vacía, activa Salida; si no, añade a $i$ al final de la cola y actualiza el máximo de cola.],
    [Salida por la puerta], [Condicional], [Cola no vacía y reloj $>=$ instante en que la puerta queda libre.],
    [Saca a la primera persona de la cola. Escribe $t_"sal,i"$ y calcula su espera en cola. Suma 1 a los evacuados y al contador de esa puerta. Marca la puerta ocupada hasta reloj $+ s$, con $s = 1 / ("1,03" dot W)$.],
    [Fin de la simulación], [Condicional], [Evacuados $>= ceil("0,95" dot N)$ (con $N = N_f dot N_p$).],
    [Guarda $T_95$ (instante de esa salida), los acumuladores y las estadísticas de la réplica. Detiene la réplica.],
  ),
  caption: [Sucesos del modelo, con su condición de activación y las acciones que ejecutan.],
) <tab-sucesos>

*Puertas.* Cada puerta es un servidor de capacidad 1 con cola FIFO. Una persona tarda en cruzarla
$ s = 1 / ("1,03" dot W) $
donde $W$ es el ancho de la puerta (0,8 m por defecto, lo que da $s approx "1,21"$ s) y $"1,03"$ personas/s por metro es la mediana del flujo específico medido @rinne2010vtt[sec. 4.5, p. 28]. Como alternativa, el mismo estudio ofrece un ajuste lineal (flujo $= "0,59" W + "0,60"$), que con $W = "0,8"$ m daría $"0,93"$ s por persona. Las rachas de salida del NIST (proceso de Hawkes @kuligowski2015stairs[sec. 5.4.2 y Apéndice E]) quedan fuera del modelo base.

*Flujo de datos.* La figura siguiente muestra cómo se mueven los datos entre las rutinas del modelo (esquema de dos fases con avance por sucesos, como en los apuntes de la asignatura).

#let nd = (fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68"))
#let nd2 = (fill: rgb("#fdf3dc"), stroke: 0.8pt + rgb("#9a7416"))
#figure(
  text(size: 8pt, diagram(
    spacing: (11mm, 11mm),
    node-inset: 6pt,
    edge-stroke: 0.7pt,
    node((0, 0), align(center)[Parámetros \ de entrada], name: <par>, shape: fletcher.shapes.rect, ..nd2),
    node((1, 0), align(center)[Rutina de \ inicialización], name: <ini>, ..nd),
    node((2, 0), align(center)[Rutina de \ temporización \ (reloj y lista \ de sucesos)], name: <tmp>, ..nd),
    node((3, 0), align(center)[Rutina del \ suceso $i$], name: <suc>, ..nd),
    node((4, 0), align(center)[Generadores \ aleatorios], name: <rng>, ..nd2),
    node((3, 1), align(center)[Estado y \ contadores], name: <est>, ..nd2),
    node((2, 1), align(center)[Rutina de \ informes], name: <inf>, ..nd),
    edge(<par>, <ini>, "->"),
    edge(<ini>, <tmp>, "->", [lista inicial]),
    edge(<tmp>, <suc>, "->", [suceso $i$]),
    edge(<suc>, (3, -1), (2, -1), <tmp>, "->", [nuevos sucesos]),
    edge(<suc>, <rng>, "<->"),
    edge(<suc>, <est>, "<->"),
    edge(<tmp>, <inf>, "->", [condición de fin]),
    edge(<est>, <inf>, "->"),
  )),
  caption: [Flujo de datos entre las rutinas del modelo. En amarillo, los datos; en verde, las rutinas.],
) <fig-flujo>

=== Distribuciones de probabilidad
Estas son las variables aleatorias de entrada. Las demás entradas son deterministas (por ejemplo, el tiempo de paso por la puerta $s$; ver la tabla de variables en la descripción del modelo). Que cada una siga la familia indicada es una hipótesis de modelado: se justifica por los estudios citados y por el criterio de los apuntes (distribuciones teóricas antes que empíricas, y las más simples cuando no hay datos de ajuste).

#figure(
  table(
    columns: (1fr, 1fr, 1fr),
    inset: 9pt,
    align: left + horizon,
    table.header([*Variable*], [*Distribución*], [*Valor*]),
    [Acciones previas (coger cosas, llamar, apagar el ordenador)], [Tres Bernoulli independientes], [$p = "0,46"$; $"0,16"$; $"0,06"$],
    [Retardo de reacción $R$], [Gamma con media dada por $K$ (nº de acciones, $K in {0,1,2,3}$)], [$R tilde "Gamma"(k, theta)$ con $k = "2,3"$ y $theta = (108 + 58 K) / "2,3"$ s. Media $108 + 58 K$ s; desviación igual a la media dividida por $sqrt("2,3")$],
    [Habitación inicial], [Uniforme discreta sobre las habitaciones de la planta], [$P = 1 / N_h$],
    [Salida elegida], [Bernoulli (principal / emergencia) con $p$ logística], [$p_"princ" = 1 / (1 + e^(-("1,18" + "2,45" ln R)))$, con $R = d_E / d_P$],
    [Velocidad en planta], [Determinista dada la densidad $D$ del nodo: $v = "1,4"(1 - "0,266" D)$ si $D > "0,54"$ pers/m², y $v = "1,2"$ m/s si no], [$D$ = personas en el nodo / área],
    [Velocidad en escalera], [Normal truncada], [$mu = "0,44"$ m/s, $sigma = "0,19"$ m/s, en $["0,07"; "1,7"]$],
  ),
  caption: [Distribuciones de probabilidad de las variables aleatorias de entrada.],
) <tab-dist>

El parámetro $k$ de la Gamma sale de ajustar por momentos los Weibull de las 14 escaleras de los edificios 4 a 8 @kuligowski2015stairs[tabla 18, p. 114], ponderados por ocupantes (tabla 12, p. 89; total 4.250): media 176,9 s, desviación 116,4 s y $k = "2,31"$. Solo tomamos la forma $k$; la media la fija Galea ($108 + 58 K$ s). Al no tener los datos individuales no hay contraste $chi^2$ ni de Kolmogorov-Smirnov. El tiempo del NIST incluye la caminata y viene de simulacros, así que esta dispersión es una cota alta.

== Descripción del modelo <sec-modelo>
Según el guion de la asignatura, el modelo se describe mediante sus elementos (entidades, atributos, variables, recursos, colas y acumuladores), su estructura lógica y las condiciones de la simulación.

=== Elementos del modelo

#figure(
  table(
    columns: (auto, 1fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Elemento*], [*Tipo (Simio)*], [*Descripción y parámetros*]),
    [Alarma], [_Source_], [Crea las $N_f dot N_p$ entidades _Persona_ en $t = 0$ (llegada simultánea) y las reparte uniformemente por las habitaciones de cada planta.],
    [Habitación / pasillo], [_Node_], [Nodo del grafo de la planta, con área $A$. Su densidad es $D$ = personas en el nodo / $A$.],
    [Conexión (puerta o paso)], [_Path_], [Longitud $L$ en metros (0 m si es una puerta). No tiene capacidad propia.],
    [Reacción], [_Server_ (capacidad $infinity$)], [Retardo $R tilde "Gamma"(k, theta)$ con media $108 + 58 K$ s. No hay cola: todas las personas reaccionan a la vez.],
    [Elección de salida], [_Decision_], [Bernoulli con $p_"princ"$ logística en $R = d_E / d_P$.],
    [Caminata por planta], [_Path_ / _TimePath_], [Camino más corto (Dijkstra). Velocidad $"1,4"(1 - "0,266" D)$ si $D > "0,54"$ pers/m², y $"1,2"$ m/s si no.],
    [Escalera principal / de emergencia], [_Path_], [Tiempo $= (f dot ell) / v$, con $f$ las plantas a bajar y $ell$ la longitud de escalera por planta. $v$ Normal(0,44; 0,19) truncada en [0,07; 1,7] m/s.],
    [Puerta principal / de emergencia], [_Server_ (capacidad 1) con cola FIFO], [Tiempo de proceso constante $s = 1 / ("1,03" dot W)$, igual en las dos puertas.],
    [Exterior], [_Sink_], [Recibe a las personas y registra $t_"sal,i"$.],
  ),
  caption: [Elementos del modelo y su correspondencia con objetos de Simio.],
) <tab-elementos>

*Entidad.* Existe un único tipo, *Persona*, con los atributos: identificador, planta $f$, habitación inicial, nº de acciones previas $K$, retardo $R_i$, salida elegida, ruta (lista de nodos), distancias $d_P$ y $d_E$ a las dos salidas, tiempo de escalera $t_"esc,i"$, instante de llegada a la puerta $t_"ll,i"$ e instante de salida $t_"sal,i"$.

*Recursos.* Dos: la puerta principal y la de emergencia, de capacidad 1 cada una y con ancho $W$. La escalera no se modela como recurso, porque no se tienen en cuenta adelantamientos ni choques en ella. Las puertas entre habitaciones no son recursos: son conexiones de longitud 0 m.

*Colas.* Una cola FIFO por puerta. Es el único sitio donde una persona espera a otras.

#figure(
  text(size: 8pt, diagram(
    spacing: (9mm, 13mm),
    node-inset: 6pt,
    edge-stroke: 0.7pt,
    node((0, 1), align(center)[*Alarma* \ #text(size: 6.5pt)[Source: $N_f dot N_p$ \ personas en $t = 0$]], shape: fletcher.shapes.pill, name: <alarma>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((1, 1), align(center)[*Reacción* \ #text(size: 6.5pt)[Server cap. $infinity$ \ Gamma, media $108 + 58 K$ s]], name: <reac>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((2, 1), [¿Salida?], shape: fletcher.shapes.diamond, name: <dec>, fill: rgb("#3b7dc4"), stroke: 0.8pt + rgb("#3b7dc4"), inset: 3pt),
    node((3, 0), align(center)[*Caminata* \ #text(size: 6.5pt)[$"1,4"(1 - "0,266" D)$]], name: <cp>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((4, 0), align(center)[*Escalera principal* \ #text(size: 6.5pt)[$f dot ell$ m; N(0,44; 0,19)]], name: <ep>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((5, 0), align(center)[*Puerta principal* \ #text(size: 6.5pt)[cap. 1, FIFO \ $s = 1 / ("1,03" W)$]], name: <pp>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((3, 2), align(center)[*Caminata* \ #text(size: 6.5pt)[$"1,4"(1 - "0,266" D)$]], name: <ce>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((4, 2), align(center)[*Escalera emergencia* \ #text(size: 6.5pt)[$f dot ell$ m; N(0,44; 0,19)]], name: <ee>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((5, 2), align(center)[*Puerta emergencia* \ #text(size: 6.5pt)[cap. 1, FIFO \ $s = 1 / ("1,03" W)$]], name: <pe>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    node((6, 1), align(center)[*Exterior* \ #text(size: 6.5pt)[Sink: registra $T_i$]], shape: fletcher.shapes.pill, name: <sink>, fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68")),
    edge(<alarma>, <reac>, "->"),
    edge(<reac>, <dec>, "->"),
    edge(<dec>, (2, 0), <cp>, "->", [$p_"princ"$], label-side: left),
    edge(<dec>, (2, 2), <ce>, "->", [$1 - p_"princ"$], label-side: right),
    edge(<cp>, <ep>, "->", [$d_i$ m]),
    edge(<ep>, <pp>, "->"),
    edge(<ce>, <ee>, "->", [$d_i$ m]),
    edge(<ee>, <pe>, "->"),
    edge(<pp>, (6, 0), <sink>, "->"),
    edge(<pe>, (6, 2), <sink>, "->"),
  )),
  caption: [Estructura lógica del modelo: recorrido de una entidad _Persona_ (en el mismo estilo que el esquema de ejemplo del guion).],
) <fig-modelo>

=== Variables del modelo <sec-variables>

#figure(
  table(
    columns: (auto, 2fr, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Tipo*], [*Variables*], [*Naturaleza*]),
    [Entrada (parámetros)], [$N_f$, $N_p$, altura $h$, longitud de escalera por planta $ell$, ancho de puerta $W$ (0,8 m por defecto), grafo de cada planta (áreas $A$ y longitudes $L$), nodos de las dos salidas, probabilidades de acciones previas, retardo base y coste por acción, $k$, coeficientes de la logística, parámetros de velocidad, flujo específico de puerta], [Deterministas (los fija el usuario)],
    [Entrada aleatoria], [$K$, retardo $R$, salida elegida, habitación inicial, velocidad en escalera], [Aleatorias (ver tabla de distribuciones)],
    [Estado], [Reloj; nº de personas en cada nodo (da $D$); cola e instante en que queda libre cada puerta; nº de evacuados], [Dependen de su valor anterior],
    [Atributos], [Los de la entidad _Persona_ (arriba)], [Por entidad],
    [Acumuladores], [Evacuados por cada puerta, suma de esperas en cola, espera máxima, tamaño máximo de cola, $T_95$ y $T_100$ de la réplica], [Se inician a 0],
    [Salida], [$T_95$ (tiempo hasta que sale el 95 %), $T_100$, % de personas por cada puerta, espera media en cola de cada puerta, tamaño máximo de cada cola, flujo medio de cada puerta], [Aleatorias (dependen de entradas aleatorias)],
  ),
  caption: [Variables de entrada, estado y salida del modelo.],
) <tab-variables>

La salida principal del estudio es $T_95$ de cada réplica; las demás se recogen porque, como indican los apuntes, es mejor registrar más medidas de las necesarias que quedarse sin datos.

=== Condiciones de la simulación <sec-condiciones>

- *Condiciones iniciales*: reloj a 0, todas las personas en sus habitaciones (ninguna ha reaccionado), colas vacías, puertas libres y contadores a 0.
- *Condición de finalización*: ha salido el 95 % de las personas, es decir, evacuados $>= ceil("0,95" dot N)$. Se puede cambiar a "han salido todas" para medir $T_100$.
- *Tipo de simulación*: finita (terminal), sin calentamiento. Cada réplica usa semillas distintas, y los resultados se promedian entre réplicas.

== Pregunta y experimentos <sec-experimentos>
El objetivo de hacer esta simulación sobre los datos del documento @kuligowski2015stairs es hacer que se parezcan lo máximo posible y responder a la siguiente pregunta principal:

#align(center)[#grid(columns: (80%))[#text("¿Cuál es el tiempo de salida medio del 95% de las personas para un edificio dado?", size: 15pt)]]

Aunque el estudio lo responda @kuligowski2015stairs[sec. 5.6.5 y Tabla 19], este no modela interacciones antes de entrar en las escaleras y elecciones de puertas principales; por lo que nuestra simulación esperamos que de unos resultado más reales.

Se escoge el 95% y no el 100% porque el último 5% tarda muchísimo más en salir, por lo que alarga muchísimo el resultado final cuando la mayoría de personas ya han salido.


Además de la pregunta principal, el modelo permite responder a estas otras:

+ ¿Cuánto cambia el tiempo si todos usan la salida principal (frente a la elección según la distancia relativa a cada salida)?
+ ¿Cuánto pesan las acciones previas a la evacuación (coger cosas, llamar, apagar el ordenador)?
+ ¿Cómo crece el tiempo con la altura y la población del edificio?
+ ¿Cuánto influye el ancho de las puertas?

*Experimentos.* En todos se simulan $R = 30$ réplicas por configuración, con semillas distintas, y se da la media de $T_95$ con su intervalo de confianza al 95 %. El escenario base es un edificio de 10 plantas con 40 personas por planta (valores de ejemplo, ajustables), puertas de 0,8 m y los parámetros de la tabla de distribuciones.

#figure(
  table(
    columns: (auto, 2fr, 1.6fr, 1.2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Exp.*], [*Qué se varía*], [*Qué se mide*], [*Responde a*]),
    [E0. Validación], [Reproducir los edificios 4 a 8 del estudio con su población (Tabla 13) y su altura (Tabla 4), sin salida de emergencia (todos a la principal) y con retardo ajustado a los simulacros], [$T_95$ simulado frente a medido (Tabla 19)], [¿Se parece el modelo a los datos reales? (el estudio llegó a $plus.minus 17 %$)],
    [E1. Base], [Nada (escenario base)], [$T_95$, % por puerta, esperas y colas], [Pregunta principal],
    [E2. Elección de puerta], [Forzar $p_"princ" in {0; "0,3"; "0,5"; "0,7"; "0,9"; 1}$ frente a la función logística], [$T_95$], [Pregunta 1 (según Sagun se espera algo más de un 20 % al pasar a todos por la principal; aquí debe salir de la distancia y la cola, no de una penalización)],
    [E3. Reacción], [Sin acciones previas ($K = 0$ para todos) frente a probabilidades del modelo], [$T_95$], [Pregunta 2],
    [E4. Tamaño], [$N_f in {5, 10, 20, 40}$ y $N_p in {20, 40, 80}$], [$T_95$], [Pregunta 3],
    [E5. Ancho de puerta], [$W in {"0,8"; "1,0"; "1,2"; "1,5"}$ m], [$T_95$, espera máxima y cola máxima], [Pregunta 4],
  ),
  caption: [Experimentos a simular y pregunta de la que cada uno aporta respuesta.],
) <tab-experimentos>

Con E0 se valida el modelo antes de usarlo; E1 responde a la pregunta principal, y E2 a E5 son análisis de sensibilidad sobre los factores que el estudio no modela. El número de réplicas puede aumentarse si la mitad del intervalo de confianza de $T_95$ supera el 5 % de su media.


= Parte II: Implementación
== Diseño
=== Clases <sec-clases>
#let src = (
  "@Layout(level=0, order=0)",
  read("../code/src/main.rs"),
).join("\n\n")

#source-diagram(src, grammar: "rust", max-height: 15cm)

*borrador*
Las escaleras no se modelan como una cola: el tiempo de bajada de cada persona se calcula directamente como (plantas a bajar $dot ell$) dividido entre $v$, con $v$ Normal truncada, y se programa como un único suceso.

== Decisiones tecnológicas
Para la implementación de la simulación vamos a usar *Rust*. Se ha elegido por mera familiaridad con el lenguaje y simplicidad del proyecto.

Para las

== Estructura del repositorio
=== Carpetas
=== Contenido de cada archivo
== Explicación del código
== Compilación y ejecución
== Ejecuciones realizadas
== Resultados
== Comparación con el estudio
== Limitaciones
- La dispersión del retardo (Gamma con $k = "2,3"$) es una cota alta: el tiempo del NIST incluye la caminata y viene de simulacros. El ajuste es por momentos, sin contraste de bondad.
- Las medias de Galea salen de muestras pequeñas (11, 6 y 2 personas) y no son lineales con el número de acciones.
- La fórmula logística de elección de salida es una deducción generada por IA a partir de tres puntos, y se apoya en oficinas de una o dos plantas.
- La constante 1,4 m/s de la velocidad en planta está pendiente de verificar en el SFPE Handbook.
- No se modelan las rachas de salida por la puerta (Hawkes), ni choques ni adelantamientos.

= Parte III: Cambios respecto al modelado inicial
Esta parte recoge qué ha cambiado respecto al modelado inicial. En cada apartado, la cita muestra lo que decía antes y debajo se justifica el cambio. La línea «Afecta a» enlaza con el lugar de la Parte I donde ya está aplicado.

== Datos del edificio <cambio-edificio>
#antes[Entrada: $N_f$, $N_p$, dimensiones de la planta $L times A$, posiciones de las dos salidas, $ell$, $p_"princ"$, factor de penalización $f_"princ" = "1,2"$, $v_0$, $mu$, $alpha$ y $beta$.]
El edificio pasa a describirse con la altura $h$ (de ella sale la longitud de escalera $ell$), el ancho de puerta $W$ y el grafo de cada planta, en lugar de un rectángulo. El valor por defecto $W = "0,8"$ m es hipótesis nuestra, pero está dentro de lo medido: en el estudio finlandés las puertas de 0,7 a 2,0 m dieron flujos parecidos @rinne2010vtt[sec. 4.5, p. 25]. Los parámetros de penalización y de Hawkes salen de la lista porque dejan de usarse.
#afecta([@tab-variables])

== Estructura del edificio y reparto de personas <cambio-grafo>
#antes[El tamaño de las plantas y el número de habitaciones vendrá dado por el usuario final, pero las rutas que siguen las personas en el modelo serán en línea recta, por lo que el tiempo vendrá dado por esa línea hacia la salida.]
#antes[Posición en la planta: uniforme en el rectángulo de la planta.]
Un rectángulo con rutas en línea recta no permite hablar de habitaciones, pasillos ni puertas. El grafo (nodos con área, conexiones con longitud) es lo mínimo que permite calcular un camino y la densidad por zona. Es una hipótesis de diseño: no hemos encontrado planos públicos con resultados de evacuación, y el propio NIST valida su simulación sin geometría interior @kuligowski2015stairs[p. 118, pie de la figura 31]. El reparto uniforme entre habitaciones es una uniforme discreta (Tema 3, diap. 20).
#afecta([@sec-suposiciones, apartado (e)], [@tab-dist], [@tab-elementos])

== Retardo antes de moverse <cambio-retardo>
#antes[Retardo de reacción: determinista dado $K$, $R = 108 + 58 K$ s.]
#antes[... y cada acción suma 58 s de _delay_.]
Se mantienen los tres Bernoulli de Averill y la media $108 + 58 K$ s de Galea, pero el retardo pasa de determinista a una Gamma. La Gamma modela el tiempo necesario para completar una tarea (Tema 3, diap. 17), y un valor fijo solo se recomienda cuando la variabilidad es pequeña (Tema 3, diap. 38); aquí el NIST mide una desviación de unos 116 s sobre una media de unos 177 s. La forma $k = "2,31"$ es un ajuste por momentos de los Weibull de @kuligowski2015stairs[tabla 18, p. 114]; descartamos usar esa Weibull directamente. Es una cota alta, porque ese tiempo incluye la caminata y viene de simulacros, y no hay contraste de bondad de ajuste porque no tenemos los datos individuales.
#afecta([@sec-suposiciones, apartado (e)], [@tab-dist])

== Camino por la planta <cambio-camino>
#antes[Camina en línea recta hasta la entrada de la escalera de la salida elegida. Su velocidad baja si hay mucha densidad de gente en la planta.]
Con un grafo, el camino más corto (Dijkstra) es la elección más simple. Se apoya en que, en las oficinas de Sagun et al., la multitud ante la puerta, las señales y los obstáculos no resultaron significativos @sagun2013salidas[sec. 4.2, pp. 454-455]. Es la opción por defecto y se probarán otras más adelante. Límite: son oficinas abiertas de una o dos plantas con ocupantes que conocían el edificio.
#afecta([@sec-suposiciones, apartado (e)], [@sec-sucesos, paso 4 de la descripción])

== Velocidad por planta <cambio-velocidad>
#antes[$v = v_0 (1 - "0,266" D)$ si $D > "0,54"$ pers/m², y $v = v_0$ si no, con $v_0 = "1,2"$ m/s y $D$ la densidad de la planta.]
Dos correcciones. La densidad se calcula por nodo, porque ahora hay nodos. Y la curva era discontinua: justo por encima de $D = "0,54"$ la fórmula daba unos $"1,03"$ m/s, un salto de casi un 14 % desde $"1,2"$ m/s. Con 1,4 en el término lineal la curva es continua en $D = "0,54"$ @kuligowski2015stairs[ec. 1, p. 34 y ec. 25, p. 111]. El 1,4 m/s (velocidad libre en pasillos del SFPE Handbook) *está pendiente de verificar*, porque en el texto extraído del PDF la constante sale ilegible.
#afecta([@sec-suposiciones, apartado (e)], [@tab-dist])

== Elección de salida <cambio-salida>
#antes[La probabilidad de que una entidad elija la puerta conocida (en nuestro caso lo simplificaremos a la principal) antes que la de emergencia es del 70 %.]
Un 70 % fijo ignora que la preferencia depende de la distancia relativa a cada salida. La tabla 1 de Sagun da el 39, 74 y 95 % de elección de la principal para $R = 1/2$, $1$ y $2$ @sagun2013salidas[tabla 1, p. 455]. La logística se ajustó por mínimos cuadrados a los log-odds de esos tres puntos y reproduce 37, 77 y 95 %. *Esta deducción la ha generado una IA*, para tener valores fuera de ese rango. Alternativa: interpolar linealmente la tabla. Límite: oficinas de una o dos plantas.
#afecta([@sec-suposiciones, apartado (e)], [@tab-dist])

== Escalera <cambio-escalera>
#antes[Modelar las escaleras como una cola de prioridad donde a mayor altura esté una persona más tarde en salir y va bajando con el tiempo.]
#antes[Escalera: longitud $f dot ell$, velocidad Normal(0,44; 0,19).]
La escalera no tiene cola propia: la velocidad medida por el NIST (tabla 5, $"0,44" plus.minus "0,19"$ m/s, rango 0,07-1,7) ya incluye el atasco medio dentro de la escalera, y no se modelan adelantamientos ni choques @kuligowski2015stairs[p. 63]. Por eso se trunca en el rango observado y el tiempo se calcula directamente como plantas a bajar por $ell$ entre la velocidad. La longitud $ell$ se deriva de la altura $h$; la regla de conversión (depende de la inclinación) está por fijar.
#afecta([@sec-suposiciones, apartado (d)], [@tab-elementos], [@sec-clases])

== Puertas: de Hawkes a servidor de tiempo constante <cambio-puertas>
#antes[Cada puerta guarda la historia de sus instantes de salida $t_j$ y su intensidad es $lambda(t) = mu + sum_(t_j < t) alpha e^(-beta (t - t_j))$, con $mu = "0,14"$, $alpha = "0,38"$ y $beta = "0,57"$. El siguiente instante de salida se genera por _thinning_ de Ogata.]
El flujo de la puerta pasa de un proceso estocástico a un tiempo de paso constante $s = 1 / ("1,03" dot W)$, tomado de mediciones directas en puertas: mediana de 1,03 personas/s por metro de ancho @rinne2010vtt[sec. 4.5, p. 28]. Con $W = "0,8"$ m resulta $s approx "1,21"$ s. Hawkes sale del modelo base por tres motivos. Los parámetros vienen de la tabla 13 del NIST, que recoge tiempos de recorrido de escalera y no salidas por una puerta @kuligowski2015stairs[tabla 13, p. 90]. El flujo medio de 0,42 personas/s es un flujo observado, no la capacidad de una puerta. Y el proceso no figura en el Tema 3.
#afecta([@sec-sucesos, apartado «Puertas»], [@tab-sucesos], [@tab-elementos], [@tab-dist])

== Penalización del 20 % en la puerta principal <cambio-penal>
#antes[La salida principal se comporta de la misma forma que la salida de emergencia pero se le añade una penalización de en el orden de un 20 % más.]
Con todos por la principal el tiempo sube un 20-21 % sobre el reparto equilibrado @sagun2013salidas[tabla 4, p. 457]. Eso es un efecto del reparto desequilibrado entre salidas, no un retardo por puerta, y el artículo no separa cuánto se debe a la distancia y cuánto al atasco. Nuestra hipótesis es que el efecto sale de la distancia recorrida y de la cola de la puerta, y el experimento E2 lo contrasta.
#afecta([@sec-suposiciones, apartado (e)], [@tab-experimentos])

== Tabla de sucesos <cambio-sucesos>
#antes[Hay cinco tipos de sucesos.]
#antes[Llegada a la puerta: reloj $= R_i + d_i / v_i + t_"esc,i"$. Salida por la puerta: reloj $>=$ instante de la siguiente salida de Hawkes.]
La velocidad pasa a depender de la densidad del nodo, que cambia con el tiempo. Un único $v_i$ calculado al terminar la reacción dejaría de ser coherente, así que se añade el suceso _Llegada a nodo_, que recalcula $D$ y $v$ en cada paso de la ruta. El tiempo hasta la puerta ya no es una fórmula cerrada sino la suma de los tramos. La condición de _Salida por la puerta_ conserva su estructura, pero ahora la puerta queda libre al cabo de un tiempo constante $s$.
#afecta([@tab-sucesos])

== Entidad, estado y condiciones iniciales <cambio-modelo>
#antes[Atributos: posición $(x, y)$, distancia $d_i$, velocidad en planta $v_i$. Estado: personas moviéndose en cada planta, historia de salidas de cada puerta. Condiciones iniciales: historias de salida vacías.]
Son consecuencias de los cambios anteriores: ya no hay posición $(x, y)$ ni un $v_i$ único, el estado cuenta personas por nodo y desaparece la historia de salidas de cada puerta. Se añaden además las filas de habitación/pasillo y conexión a la tabla de elementos.
#afecta([@sec-modelo], [@tab-elementos], [@tab-variables], [@sec-condiciones])

== Preguntas y experimentos <cambio-experimentos>
#antes[¿Cuánto cambia el tiempo si todos usan la salida principal (frente al reparto 70/30)?]
#antes[¿Importa que las salidas por la puerta sean en rachas, o bastaría un flujo constante con la misma media? (E5: Hawkes frente a Poisson con la misma intensidad media.)]
#antes[E2: $p_"princ" in {0; "0,3"; "0,5"; "0,7"; "0,9"; 1}$.]
$p_"princ"$ ya no es un parámetro sino una función de $R$, así que E2 pasa a forzar valores fijos y compararlos con la logística. Sin Hawkes no tiene sentido comparar rachas con Poisson, así que la pregunta 4 y E5 pasan a medir el efecto del ancho de puerta $W$, el parámetro nuevo. E0, E1, E3 y E4 no cambian de fondo.
#afecta([@sec-experimentos], [@tab-experimentos])

== Fuentes y referencias <cambio-fuentes>
#antes[Con simulaciones en EXODUS, que todos usen la puerta principal alarga la evacuación en torno a un 20 %. (Además, el estudio de Kuligowski 2010 respaldaba el 70 % de puerta principal.)]
Galea (ya citado en el texto, pero ausente de la lista de estudios) y VTT 2562, que aporta el flujo de las puertas, se añaden a la lista. El +20 % de Sagun ya no se interpreta como retardo de la puerta, y Kuligowski 2010 queda como contexto porque su 70 % y su espera de 10,4 min ya no intervienen. Averill y Sagun se mantienen, con otro papel: porcentajes de acciones previas y elección de salida.
#afecta([@sec-intro])

= Conclusiones y trabajo futuro

#bibliography("bibliografia.yml", title: "Referencias" )
