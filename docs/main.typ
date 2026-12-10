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
#let antes(de: [modelado inicial], body) = quote(block: true, attribution: de, body)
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
// Citas cortas: el localizador va a una nota al pie (bibliografía en estilo chicago-notes)
#let nist(loc) = cite(<kuligowski2015stairs>, supplement: loc)
#let kul10(loc) = cite(<kuligowski2010incendio>, supplement: loc)
#let averill(loc) = cite(<averill2005ocupantes>, supplement: loc)
#let galea(loc) = cite(<galea2012wtc>, supplement: loc)
#let sagun(loc) = cite(<sagun2013salidas>, supplement: loc)
#let vtt(loc) = cite(<rinne2010vtt>, supplement: loc)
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


// Referencias a decisiones: dec(n) marca la fila del registro; D(n) enlaza a ella
#let dec(n) = [#box(text(weight: "bold")[D#n])#label("dec-" + str(n))]
#let D(n) = link(label("dec-" + str(n)))[#text(weight: "bold")[D#n]]
#let dd(..ns) = ns.pos().map(D).join(", ")
// Marcador de apartado pendiente de debatir
#let pendiente(body) = block(
  width: 100%,
  inset: 14pt,
  radius: 4pt,
  fill: luma(245),
  stroke: (paint: gris, thickness: 0.8pt, dash: "dashed"),
)[
  #set text(fill: gris)
  #align(center)[*POR DEBATIR* \ #body]
]

/*************************************
 *              Páginas              *
 *************************************/
= Parte I: Modelo
En esta parte se describe *qué* simulamos. El *porqué* de cada elección (de dónde sale cada valor, qué hemos omitido y qué es hipótesis nuestra) está en la Parte II, y las referencias «D1», «D2»… enlazan con ese registro.

== Introducción y objetivo <sec-intro>
Nuestro objetivo es construir un simulador que determine el tiempo de salida de un grupo de personas de forma realista, a partir de la estructura detallada de los planos de un edificio que ha de ser desalojado por una emergencia.

Ningún estudio da por sí solo todo lo que necesitamos, así que el modelo es un ensamblaje de varias fuentes: de unas sale el comportamiento en la escalera, de otras el retardo antes de moverse, la elección de salida o el flujo por las puertas. Hemos supuesto que, juntas, siguen coincidiendo con la realidad, y esa suposición es lo primero que hay que comprobar.

Nos basamos en seis estudios:

- *Kuligowski et al. (NIST, 2015).* Simulacros de evacuación grabados en 14 edificios de hasta 62 plantas: cuánto tarda cada persona en empezar a bajar, a qué velocidad baja y cuántas personas hay a la vez en cada tramo#nist[Resumen ejecutivo; tabla 4; sec. 4.1.5, 4.3 y 4.4]. Aporta la velocidad en escalera, la forma del retardo y la velocidad en planta. Además recoge retardos medios de otros simulacros, entre ellos el de Gwynne (2007), de donde sale la media del retardo#nist[sec. 2.1 y tabla 1, pp. 10-12].
- *Kuligowski (2010).* Incendio real de 2008 en un edificio de oficinas de 32 plantas y unas 4.400 personas, con una muestra de 375 cuestionarios. La espera media hasta empezar a bajar fue de 10,4 min#kul10[p. 5 y 6; tabla 1, p. 6]. Queda como contexto: ya no fija ningún parámetro.
- *Averill (2005).* Diapositivas sobre el 11-S (no sobre el atentado de 1993), basadas en 225 entrevistas en persona, 803 telefónicas y 6 grupos de discusión. Describe las acciones previas a la evacuación más frecuentes#averill[diap. «Collection of First Person Accounts», «Building Population» y 25]. Queda como contexto: ya no fija ningún parámetro (#dd(4)).
- *Galea et al. (2012).* Estudio británico del 11-S. Su tiempo de respuesta según las tareas previas#galea[tabla V, p. 513] se estudió como retardo base, pero se descartó (#dd(5, 6)).
- *Sagun et al. (2013).* Qué salida elige la gente: simulacros en tres oficinas abiertas (41, 97 y 86 participantes), donde la principal concentró el 92 %, 51 % y 70 % de los evacuados#sagun[sec. 3.2.1, 4.1.4 y figura 7]. Su tabla 1 da la probabilidad de elegir la principal según la distancia relativa#sagun[tabla 1, p. 455]. Que todos usen la principal alarga la evacuación en torno a un 20 %#sagun[sec. 4.3 y tabla 4], si las suposiciones coinciden con la realidad deberíamos observar esa proporción.
- *Rinne et al. (VTT, 2010).* Datos de evacuaciones en Finlandia. De aquí sale el flujo mediano de una puerta, 1,03 personas/s por metro de ancho#vtt[sec. 4.5, p. 28].


=== Pregunta principal <sec-pregunta>
#align(center)[#grid(columns: (80%))[#text("¿Puede un simulador construido a partir de varias fuentes determinar de forma realista el tiempo de salida de un grupo de personas, dada la estructura detallada de un edificio?", size: 15pt)]]

La medida de salida es $T_95$, el instante en que ha salido el 95 % de las personas. Se escoge el 95 % y no el 100 % porque el último 5 % tarda muchísimo más en salir y alarga el resultado cuando la mayoría ya ha salido.

El estudio del NIST ya da tiempos de evacuación#nist[sec. 5.6.5 y tabla 19], pero no modela las interacciones antes de entrar en las escaleras ni la elección de puerta, así que esperamos que nuestra simulación se acerque más a la realidad. Esa expectativa también hay que comprobarla (ver @sec-experimentos).

== Descripción del sistema <sec-descripcion>

Se ha elegido un enfoque *orientado a procesos*: se describe el recorrido de una persona cualquiera por el edificio, y después se traduce a sucesos (tabla de sucesos de la sección @sec-sucesos).

*Descripción verbal de las acciones del sistema.* El sistema es un edificio de oficinas de $N_f$ plantas con $N_p$ personas por planta, con dos salidas: la *principal* y la de *emergencia*. Cada una tiene su escalera y su puerta a la calle. Cada planta es un grafo de habitaciones y pasillos (ver #D(2)).

+ En $t = 0$ suena la alarma. Todas las personas están en su puesto, en una habitación de su planta elegida de forma uniforme.
+ Cada persona espera un retardo antes de moverse, sorteado de una Gamma de media 101 s (ver #D(5)). En ese retardo van incluidas las acciones previas (coger sus cosas, llamar por teléfono, apagar el ordenador…), que no se modelan por separado (ver #D(4)).
+ Su salida queda elegida desde $t = 0$: la principal con probabilidad $p_"princ"$ (función logística de la distancia relativa a ambas salidas) y la de emergencia con el resto (ver #D(10)), y con ella el camino que seguirá y, por tanto, la primera puerta que cruzará. Terminado el retardo, se pone en marcha. Como las distancias del grafo no cambian durante la evacuación, decidir en $t = 0$ o al acabar el retardo es estadísticamente equivalente.
+ Recorre el camino más corto hasta la escalera de la salida elegida, nodo a nodo. Dentro de cada nodo anda en línea recta: del centro de su habitación a la primera puerta, de la puerta por la que entra a la siguiente y, en el rellano, de la puerta al centro, donde empieza la escalera. En cada nodo su velocidad baja si hay mucha densidad de gente. Cada puerta del camino es un canal de la sala que deja: si está ocupada espera su turno (FIFO) junto a ella y la cruza en un tiempo $s$ que depende de su ancho.
+ Baja las escaleras hasta la planta baja a una velocidad Normal truncada, observada en los simulacros. No se modelan choques ni adelantamientos.
+ Llega a la puerta de su salida. Si está ocupada se pone en la cola de esa puerta (FIFO). Cruzar la puerta ocupa a la persona un tiempo constante $s = 1 / ("1,03" dot W)$; las dos puertas se comportan igual.
+ Al cruzar la puerta, la persona abandona el sistema y se anota su tiempo de salida.

== Elementos del modelo <sec-modelo>
Podemos describir el modelo de la siguiente manera:

#figure(
  table(
    columns: (auto, 1fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Elemento*], [*Categoría*], [*Descripción y parámetros*]),
    [Alarma], [Origen de entidades], [Crea las $N_f dot N_p$ entidades _Persona_ en $t = 0$ (llegada simultánea) y las reparte uniformemente por las habitaciones de cada planta (#dd(3)).],
    [Habitación / pasillo], [Zona del sistema], [Nodo del grafo de la planta, con área $A$. Su densidad es $D$ = personas en el nodo / $A$ (#dd(2)).],
    [Conexión (puerta o paso)], [Camino], [Une dos salas con pared común y está en el centro del tramo de pared que comparten. Una puerta es un canal de servicio de la sala que se deja, con tiempo $s = 1 / ("1,03" dot W)$. Un paso es una abertura sin capacidad que se cruza al momento, más un largo extra opcional (0 m por defecto) (#dd(2, 12)).],
    [Reacción], [Retardo sin cola (capacidad $infinity$)], [Retardo $R tilde "Gamma"(k, theta)$ con $k = "2,3"$ y media $101$ s. No hay cola: todas las personas reaccionan a la vez (#dd(4, 5, 6)).],
    [Elección de salida], [Punto de decisión aleatorio], [Bernoulli con $p_"princ"$ logística en $R = d_E / d_P$ (#dd(10)).],
    [Caminata por planta], [Desplazamiento], [Camino más corto sobre los puntos de conexión. Dentro de cada nodo, un tramo recto (centro de la habitación $->$ puerta, puerta $->$ puerta, puerta $->$ centro del rellano) a la velocidad del nodo en que se anda: $"1,4"(1 - "0,266" D)$ si $D > "0,54"$ pers/m², y $"1,2"$ m/s si no (#dd(7, 8)).],
    [Escalera principal / de emergencia], [Desplazamiento], [Tiempo $= (f dot ell) / v$, con $f$ las plantas a bajar y $ell$ la longitud de escalera por planta. $v$ Normal(0,44; 0,19) truncada en $["0,07"; "1,7"]$ m/s (#dd(9)).],
    [Puerta principal / de emergencia], [Recurso con cola FIFO], [Tiempo de proceso constante $s = 1 / ("1,03" dot W)$, igual en las dos puertas (#dd(12)). Donde $W$ puede ser el ancho de la puerta principal, de emergencia  o del resto.],
    [Exterior], [Salida del sistema], [Recibe a las personas y registra $t_"sal,i"$.],
  ),
  caption: [Elementos del modelo y categoría teórica a la que pertenece cada uno.],
) <tab-elementos>


*Entidad.* Existe un único tipo, *Persona*, con los atributos: identificador, planta $f$, habitación inicial, retardo $R_i$, salida elegida, probabilidad $p_"princ"$ con que se sorteó, ruta (lista de conexiones), distancias $d_P$ y $d_E$ a las dos salidas, tiempo de escalera $t_"esc,i"$, instante de llegada a la puerta $t_"ll,i"$ e instante de salida $t_"sal,i"$. Todos salvo los dos últimos quedan fijados en el Inicio de la simulación.

*Recursos.* Cada habitación o pasillo es un servidor con tantos canales como puertas tiene: puede haber tanta gente cruzando a la vez como puertas, aunque no tienen por qué usarse todas, porque cada persona sale por la puerta que marca su camino más corto (puede que solo se use una de tres). Cada canal atiende a una persona a la vez con tiempo $s = 1 / ("1,03" dot W)$, así que el ancho de las puertas fija la frecuencia de salida de la sala (#D(12)). Las puertas a la calle, principal y de emergencia, son los canales de salida del edificio. La escalera no es un recurso: no tiene cola y su tiempo se calcula directamente (#D(9)).

*Colas.* Una cola FIFO por cada puerta (canal).


=== Variables del modelo <sec-variables>

#figure(
  table(
    columns: (auto, 2fr, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Tipo*], [*Variables*], [*Naturaleza*]),
    [Entrada], [- $N_f$, $N_p$,
      - altura $h$,
      - ancho de puerta $W$ (0,8 m por defecto),
      - planta tipo: rectángulo de cada sala (área $A$ y centro), conexiones entre salas con pared común (de ella sale su punto), anchos $W$ de las puertas y largo extra opcional de los pasos,
      - semilla y número de réplicas], [Los fija el usuario en `edificio.toml`],
    [Parámetros], [
      - longitud de escalera por planta $ell = h/(N_f-1)$,
      - media del retardo y $k$,
      - coeficientes de la logística,
      - parámetros de velocidad,
      - flujo específico de puerta], [Pueden ajustarse en la configuración],
    [Entrada aleatoria], [Retardo $R$, salida elegida, habitación inicial, velocidad en escalera], [Aleatorias (ver tabla de distribuciones)],
    [Estado], [Reloj; nº de personas en cada nodo; cola e instante en que queda libre cada puerta; nº de evacuados], [Dependen de su valor anterior],
    [Acumuladores], [Evacuados por cada puerta, suma de esperas en cola, espera máxima, tamaño máximo de cola, $T_95$ y $T_100$ de la réplica], [Se inician a 0],
    [Salida], [$T_95$ (tiempo hasta que sale el 95 %), $T_100$, % de personas por cada puerta, espera media en cola de cada puerta, tamaño máximo de cada cola, flujo medio de cada puerta], [Aleatorias (dependen de entradas aleatorias)],
  ),
  caption: [Variables de entrada, estado y salida del modelo.],
) <tab-variables>

La salida principal del estudio es $T_95$ de cada réplica; las demás se recogen porque es mejor registrar más medidas de las necesarias que quedarse sin datos.



== Estructura lógica <sec-estructura>
#figure(
  pendiente[Esquema del recorrido de una entidad _Persona_ por el modelo. \ Se debate en la conversación antes de dibujarlo.],
  caption: [Estructura lógica del modelo (pendiente).],
) <fig-modelo>

== Distribuciones de probabilidad <sec-dist>
#figure(
  pendiente[Tabla de variables aleatorias de entrada y sus distribuciones. \ Se debate en la conversación antes de fijarla. \ Valores provisionales: ver el registro de decisiones (#dd(4, 5, 8, 9, 10)).],
  caption: [Distribuciones de probabilidad de las variables aleatorias de entrada (pendiente).],
  kind: table,
) <tab-dist>

== Sucesos y flujo de datos <sec-sucesos>

*Tabla de sucesos.* Hay ocho tipos de sucesos. Los planificados ocurren en un instante calculado de antemano; los condicionales dependen del estado del sistema.

#figure(
  table(
    columns: (auto, auto, 1fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Suceso*], [*Tipo*], [*Condición de activación*], [*Acciones (datos que lee y escribe)*]),
    [Inicio de la simulación], [Planificado], [Reloj $= 0$.],
    [Crea las $N_f dot N_p$ personas, las coloca en sus habitaciones (cuentan para la densidad) y sortea el retardo $R_i$ de cada una. Para cada persona lee por Dijkstra $d_P$ y $d_E$ (lee los centros y los puntos de conexión de la planta), obtiene $R$ y $p_"princ"$, sortea la salida y escribe salida elegida, $p_"princ"$, ruta (con ella, su primera puerta) y tiempo de bajada de escalera $t_"esc,i"$. Programa un Fin de reacción por persona. Pone a cero contadores y colas, y deja cada puerta libre.],
    [Fin de reacción], [Planificado], [Reloj $= R_i$ de la persona $i$.],
    [No decide nada: la persona se pone en marcha. Lee el área $A$ y el número de personas de su habitación, calcula $v(D)$ y empieza el primer tramo, del centro de la habitación al punto de la primera conexión de su ruta (distancia $d$): programa el Fin de tramo en reloj $+ d / v$.],
    [Fin de tramo], [Planificado], [Reloj $=$ instante en que $i$ termina el tramo recto que anda dentro de su nodo.],
    [Si está en el centro del rellano de su escalera, deja el nodo y programa la Llegada a la puerta de la calle en reloj $+ t_"esc,i"$. Si está ante una puerta, entra en su cola (y la cruza si está libre). Si está ante un paso, lo cruza al momento: programa la Llegada a nodo en reloj $+ "largo" / v(D)$ (en el mismo instante si no tiene largo).],
    [Llegada a nodo], [Planificado], [Reloj $=$ instante en que $i$ llega al punto de entrada del siguiente nodo de su ruta (tras cruzar una puerta o un paso).],
    [Actualiza el número de personas del nodo que deja y del que ocupa (da la densidad $D$): una persona cuenta en un nodo mientras lo recorre y mientras espera o cruza su puerta. Lee el área $A$ del nodo nuevo, calcula $v(D)$ y empieza el siguiente tramo recto, del punto de entrada al de la siguiente conexión o, en el rellano, a su centro (distancia $d$): programa el Fin de tramo en reloj $+ d / v$.],
    [Llegada a la puerta de la calle], [Planificado], [Reloj $=$ fin de la bajada por la escalera.],
    [Escribe el instante de llegada $t_"ll,i"$. Si la puerta está libre y la cola vacía, empieza a cruzarla; si no, añade a $i$ al final de la cola y actualiza el máximo de cola.],
    [Fin de cruce de puerta], [Planificado], [Reloj $=$ inicio del cruce $+ s$, con $s = 1 / ("1,03" dot W)$.],
    [Calcula la espera en cola de quien cruzó. Si la puerta es interior, provoca su Llegada a nodo al otro lado. Si es de la calle, escribe $t_"sal,i"$ y suma 1 a los evacuados y al contador de esa puerta. Si la cola no está vacía, empieza a cruzar la primera persona.],
    [Marca de $T_95$], [Condicional], [Evacuados $= ceil("0,95" dot N)$ (con $N = N_f dot N_p$).],
    [Guarda $T_95$, el instante de esa salida. La réplica sigue.],
    [Fin de la simulación], [Condicional], [Evacuados $= N$.],
    [Guarda $T_100$, los acumuladores y las estadísticas de la réplica. Detiene la réplica.],
  ),
  caption: [Sucesos del modelo, con su condición de activación y las acciones que ejecutan.],
) <tab-sucesos>



*Puertas.* Cada puerta, interior o a la calle, es un canal de capacidad 1 con cola FIFO de la sala que se deja. Cruzarla lleva
$ s = 1 / ("1,03" dot W) $
con $W$ el ancho de esa puerta (0,8 m por defecto, es decir $s approx "1,21"$ s). De dónde sale el 1,03 y qué alternativas hay: #dd(12).


*Implementación del grafo de evacuación.* El edificio se lee de `edificio.toml`. Se describe una planta tipo que se repite en las $N_f$ plantas. Cada sala es un rectángulo (posición, ancho y fondo) y de él salen su área $A$, su centro y su dibujo. Cada conexión une dos salas que comparten pared, y su punto es el centro del tramo de pared común: es el mismo punto donde la interfaz dibuja la puerta. Si dos salas conectadas no comparten un tramo de pared de largo positivo, el archivo se rechaza con un error. Una conexión es una puerta (con ancho $W$; si se omite se usa el ancho del resto) o un paso, una abertura que puede llevar un largo extra (0 m por defecto). Dos salas especiales son los rellanos de la escalera principal y de la de emergencia, y en la planta baja comunican con su puerta a la calle. Al leer el archivo se comprueba que toda habitación llega a alguna escalera.

Dentro de una sala se anda en línea recta, porque los rectángulos son convexos. Dijkstra trabaja sobre los puntos de conexión, cada uno visto desde sus dos salas: las aristas son la recta entre dos puntos de una misma sala y el cruce de la conexión (0 m en una puerta, el largo en un paso). El origen es el centro de la habitación y el destino, el centro del rellano. Así se obtienen $d_P$ y $d_E$ para cada habitación, y la ruta fija de cada persona es el camino más corto hasta la escalera que sortea (#D(7)); la suma de sus tramos es esa misma distancia. Todo esto se decide en el Inicio de la simulación, no al acabar el retardo: la geometría de la planta no cambia durante la réplica, así que el resultado es estadísticamente equivalente y desde $t = 0$ se conoce la salida y la primera puerta de cada persona. Los números aleatorios se consumen siempre en el mismo orden, planta a planta y persona a persona: habitación, retardo, un uniforme para la salida (solo si las dos escaleras son accesibles) y velocidad en escalera; los sucesos posteriores no consumen azar. Los sucesos se guardan en una lista ordenada por instante; a igual instante se respeta el orden en que se programaron. Cada réplica usa su propia semilla (la base más el número de réplica), así que una misma semilla reproduce la misma réplica. La velocidad en escalera se sortea siempre, aunque la persona esté en la planta baja (allí $t_"esc" = 0$), para que el consumo de números aleatorios no dependa de la planta. Para que la recta de velocidad de #D(8) no llegue a 0 con densidades muy altas, la velocidad en planta tiene un mínimo de 0,1 m/s.

La réplica termina cuando sale la última persona, y al salir la número $ceil("0,95" dot N)$ se anota $T_95$. La visualización toma una instantánea del estado cada segundo y marca $T_95$ en la línea de tiempo. El panel de resultados y el CSV presentan, por réplica y en media, $T_95$, $T_100$, los tiempos medios de evacuación, reacción y espera, y por cada puerta a la calle los evacuados, su porcentaje, la espera media y máxima, la cola máxima y el flujo medio. Para cada escalera dan cuántas personas la bajan y cada cuántos segundos sale una.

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


== Condiciones de la simulación <sec-condiciones>
- *Condiciones iniciales*: reloj a 0, todas las personas en sus habitaciones (ninguna ha reaccionado), colas vacías, puertas libres y contadores a 0.
- *Condición de finalización*: han salido todas las personas ($T_100$). Al salir el 95 % (evacuados $= ceil("0,95" dot N)$) se anota $T_95$ y la réplica continúa.
- *Tipo de simulación*: finita (terminal), sin calentamiento. Cada réplica usa semillas distintas, y los resultados se promedian entre réplicas.



== Experimentos <sec-experimentos>
#pendiente[Las pruebas están por definir. \ La idea es simular un edificio concreto, con sus plantas especificadas, y analizar los resultados de salida para comprobar si las fuentes ensambladas dan resultados coherentes con la realidad. Qué se mide y con qué se compara se decide más adelante.]



= Parte II: Decisiones de modelado
En esta parte se justifica *por qué* el modelo es como es. Cada decisión tiene un identificador (D1, D2…) al que se refiere la Parte I, y un tipo que dice de dónde viene.

== Criterio y tipos de decisión <sec-criterio>
#figure(
  table(
    columns: (auto, 1fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Tipo*], [*Significa*], [*Cómo se justifica*]),
    [*T*], [Tomada de un estudio], [Valor o forma con cita de la fuente.],
    [*O*], [Observada en los estudios y no modelada], [Se dice qué observan y por qué la omitimos.],
    [*H*], [Hipótesis propia], [No hay dato en las fuentes: se dice el motivo y el límite.],
    [*E*], [Sustituida o eliminada], [Estaba en el modelado inicial; qué la sustituyó y qué nos hizo cambiarla está en la Parte III.],
  ),
  caption: [Tipos de decisión.],
) <tab-tipos>

== Registro de decisiones <sec-decisiones>
#[
  #show figure: set block(breakable: true)
  #figure(
    text(size: 9pt, table(
      columns: (auto, 3fr, auto, 1.5fr, 3fr),
      inset: 4pt,
      align: left + top,
      table.header([*ID*], [*Decisión y valor*], [*Tipo*], [*Fuente*], [*Por qué y límites*]),

      table.cell(colspan: 5, fill: luma(235))[*Edificio y estructura*],
      [#dec(1)], [*Datos del edificio.* Entrada: $N_f$ plantas con $N_p$ personas cada una (como en una oficina), altura $h$ (de ella sale la longitud de escalera por planta $ell$) y ancho de puerta $W$ ("0,8" m por defecto).],
      [H], [—],
      [Hipótesis nuestras. $W = "0,8"$ m está dentro de lo medido: las puertas de 0,7 a 2,0 m dieron flujos parecidos#vtt[sec. 4.5, p. 25]. Para las escaleras cada tramo mide $ell = h/(N-1)$, porque consideramos que la escalera empieza desde el suelo de la planta más alta hasta el  suelo del bajo.],

      [#dec(2)], [*Estructura de la planta.* Cada planta es un grafo. Nodo: habitación o pasillo, un rectángulo con área $A$ y centro. Conexión: puerta, con ancho $W$, o paso, con un largo extra opcional (0 m por defecto), entre dos salas con pared común; está en el centro del tramo de pared que comparten. Dentro de un nodo se anda en línea recta entre su centro y los puntos de conexión. Cada sala es un servidor con un canal por puerta (#dd(12)).],
      [H], [Apoyo: NIST#nist[p. 118, figura 31]],
      [Hipótesis de diseño: no hay planos públicos con resultados de evacuación, y el propio NIST valida su simulación sin geometría interior. El grafo es lo mínimo que permite calcular caminos y densidad por zona. La recta dentro de cada sala ignora muebles y obstáculos, y la puerta se coloca siempre en el centro de la pared común. Cambió respecto a una versión anterior: Parte III.],

      [#dec(3)], [*Reparto inicial.* Las personas aparecen solo en habitaciones, con $P = 1 / N_h$ en cada una ($N_h$ = habitaciones de la planta).],
      [H], [Tema 3, diap. 20 (uniforme discreta)],
      [El NIST reparte a los agentes aleatoriamente por plantas, pero no dentro de ellas: el reparto por habitaciones es elección nuestra.],

      table.cell(colspan: 5, fill: luma(235))[*Persona antes de moverse*],
      [#dec(4)], [*Acciones previas.* No se modelan por separado (coger sus cosas, llamar por teléfono, apagar el ordenador, hablar con otros, ayudar a otros, buscar a alguien). Su efecto ya está dentro del retardo de #dd(5).],
      [E], [Averill#averill[diap. 25]; NIST#nist[sec. 2.1 y tabla 1, pp. 10-12]],
      [Se habían modelado como seis Bernoulli independientes con los porcentajes del 11-S de Averill (46, 16, 6, 70, 30 y 23 %), sumando un coste por acción al retardo. Pero los retardos medidos en simulacros con alarma ya incluyen esas acciones: en el de Purser y Raggio la gente recogió sus cosas y la media fue de 46 s, y en el de Proulx y Bénichou se vistieron, cogieron objetos de valor y guardaron archivos. Sumarlas aparte las contaría dos veces. Qué cambió y por qué: Parte III.],

      [#dec(5)], [*Retardo de reacción.* $R tilde "Gamma"(k, theta)$ con $k = "2,3"$ y media $101$ s. Desviación = media / $sqrt(k)$ ($approx 67$ s).],
      [T], [Gwynne (2007), recogido por el NIST (media)#nist[sec. 2.1 y tabla 1, pp. 10-12]; NIST ($k$)#nist[tabla 18, p. 114; tabla 12, p. 89]],
      [La media es la de Gwynne (2007) en una oficina de 4 plantas con alarma de tono y luz (348 personas, de 19 a 269 s), la más parecida a un edificio de oficinas genérico. Se descartó el valor de Galea (1,8 min sin tareas y ≈ 58 s por acción): sale del 11-S, se mide desde el impacto y no desde una alarma, toma el extremo superior de cada intervalo de tiempo y parte de muestras de 11, 6 y 2 personas#galea[tabla V y sec. «Response times», pp. 512-513]. Con él y las acciones la media quedaba entre 147 y 218 s, por encima de los simulacros en oficinas y tiendas de la tabla 1 del NIST (25 a 141 s; la excepción es Proulx y Bénichou, con 329 s). Un valor fijo ignora la variabilidad: el NIST mide unos 116 s de desviación sobre unos 177 s de media. $k = "2,31"$ sale de ajustar por momentos los Weibull de las escaleras del NIST (edificios 4 a 8); solo tomamos $k$. Límites: ese tiempo incluye la caminata y viene de simulacros, así que la dispersión es una cota alta (con $k = "2,3"$ y media 101 s, los extremos esperables en 348 personas serían de unos 5 a 380 s, más anchos que los 19 a 269 s observados); sin datos individuales no hay contraste de bondad; la media sale de un único edificio, y como sensibilidad se probará 141 s, la de la oficina de 11 plantas del mismo estudio.],

      [#dec(6)], [*Coste por acción previa.* Descartado: ≈ 58 s por cada acción, igual para las seis.],
      [E], [Galea#galea[tabla V, p. 513]],
      [Salía de Galea (0,97 min por tarea de acción, y 1,56 min por tarea de información, que no separábamos), con muestras de 11, 6 y 2 personas y tiempos que no crecen linealmente con el número de acciones (1,8; 2,9; 4,0; 4,0 min). Además, el retardo de #dd(5) ya incluye las acciones.],

      table.cell(colspan: 5, fill: luma(235))[*Movimiento*],
      [#dec(7)], [*Camino por la planta.* El más corto (Dijkstra sobre los puntos de conexión) desde el centro de la habitación hasta el centro del rellano de la salida elegida; su longitud es la suma de los tramos rectos dentro de cada nodo (centro $->$ puerta, puerta $->$ puerta, puerta $->$ centro del rellano) más el largo de los pasos.],
      [H], [Sagun#sagun[sec. 4.2, pp. 454-455]],
      [Es la opción más simple y la de por defecto: se probarán otras. Nos apoyamos en que la multitud, las señales y los obstáculos no resultaron significativos. Límite: oficinas de una o dos plantas con ocupantes que conocían el edificio.],

      [#dec(8)], [*Velocidad por planta.* Determinista según la densidad $D$ del nodo (personas en el nodo / área): $v = "1,2"$ m/s si $D <= "0,54"$ pers/m², y $v = "1,4" (1 - "0,266" D)$ si $D > "0,54"$, con un mínimo de 0,1 m/s.],
      [T], [NIST#nist[ec. 1, p. 34 y ec. 25, p. 111] (SFPE Handbook)],
      [Con 1,4 la curva es continua en $D = "0,54"$. El mínimo de 0,1 m/s es hipótesis nuestra: la recta llega a 0 con $D approx "3,76"$ pers/m² y la persona no se movería nunca. *Pendiente verificar el 1,4 m/s* (velocidad libre en pasillos del SFPE Handbook): en el texto extraído del PDF la constante sale ilegible.],

      [#dec(9)], [*Escalera.* Sin cola propia. $v tilde$ Normal(0,44; 0,19) truncada en $["0,07"; "1,7"]$ m/s. Tiempo $= (f dot ell) / v$.],
      [T], [NIST#nist[tabla 5, p. 63]],
      [La velocidad medida ya incluye el atasco medio dentro de la escalera; añadir una cola la penalizaría dos veces. Se trunca en el rango observado.],

      table.cell(colspan: 5, fill: luma(235))[*Elección de salida*],
      [#dec(10)], [*Elección de salida.* Bernoulli con $p_"princ" = 1 / (1 + e^(-("1,18" + "2,45" ln R)))$ y $R = d_E / d_P$ (distancia a la emergencia entre distancia a la principal).],
      [H], [Sagun, tabla 1#sagun[tabla 1, p. 455]],
      [La preferencia depende de la distancia relativa. Ajuste a los tres puntos de Sagun (39, 74 y 95 % para $R = 1/2$, $1$ y $2$). *La deducción la ha generado una IA* (ver @sec-logistica). Límites: oficinas de una o dos plantas; fuera de $R in [1/2, 2]$ es extrapolación.],

      [#dec(11)], [*Sin penalización del 20 % en la principal.*],
      [E], [Sagun#sagun[sec. 4.3 y tabla 4]],
      [Con todos por la principal el tiempo sube un 20-21 %, pero es un efecto del reparto desequilibrado, no un retardo de la puerta. Esperamos que salga de la distancia recorrida y de la cola de la puerta.],

      table.cell(colspan: 5, fill: luma(235))[*Puertas*],
      [#dec(12)], [*Puerta.* Canal de capacidad 1 de la sala que se deja, con cola FIFO y tiempo de paso constante $s = 1 / ("1,03" dot W)$ ($s approx "1,21"$ s con $W = "0,8"$ m). Vale para las puertas interiores y para las de la calle: la sala admite a la vez tantas personas como puertas tiene, y el ancho de cada puerta fija su frecuencia de salida.],
      [T], [VTT#vtt[sec. 4.5, p. 28]],
      [1,03 personas/s por metro es la mediana medida. Un ajuste lineal alternativo (flujo $= "0,59" W + "0,60"$) daría $"0,93"$ s#vtt[figura 11, p. 26].],

      table.cell(colspan: 5, fill: luma(235))[*Observado en los estudios y no modelado, o sustituido*],
      [#dec(13)], [*Comportamiento en grupo.* No se modela: ni el agrupamiento en la escalera ni hablar, ayudar o buscar a alguien durante el movimiento. Solo se recoge su efecto en el retardo previo (#dd(5)).],
      [O], [NIST#nist[sec. 5.4.2]; Averill#averill[diap. 25]],
      [Los estudios lo observan (por ejemplo, seguir a un líder acelera la salida), pero no hay datos para hacerlo a nivel de individuo.],

      [#dec(14)], [*Choques y adelantamientos.* No se modelan.],
      [O], [NIST#nist[sec. 2.2.5 y 6.5]],
      [El estudio midió el agrupamiento pero no tuvo en cuenta choques ni adelantamientos, y nosotros tampoco.],

      [#dec(15)], [*Individualidad.* Edad, peso, cansancio, personalidad y efectos personales no se modelan.],
      [O], [NIST#nist[Resumen ejecutivo]],
      [No son imprescindibles para el tiempo final.],

      [#dec(16)], [*Forma de la escalera.* No se modela. Solo intervienen $ell$ y la velocidad individual medida.],
      [O], [NIST#nist[Resumen ejecutivo y sec. 6.4]],
      [El NIST no observó un efecto significativo del ancho ni de la altura del escalón.],

      [#dec(17)], [*Rachas de salida por la puerta (proceso de Hawkes).* Fuera del modelo base; sustituidas por #dd(12).],
      [E], [NIST#nist[sec. 5.4.2 y apéndice E]],
      [Sus parámetros vienen de la tabla 13 del NIST, que recoge tiempos de recorrido de escalera y no salidas por una puerta, y el informe avisa de que su significado físico es menos claro#nist[tabla 13, p. 90; sec. 5.7, nota 27]. La tabla 12 sí representa el flujo por la puerta de la base, pero sus parámetros son muy distintos y no los hemos probado. El flujo medio de 0,42 personas/s es un flujo observado, no la capacidad de una puerta. Además, la velocidad ya depende de la densidad: dejarlo penalizaría dos veces. Y no figura en el Tema 3.],

      [#dec(18)], [*Weibull del NIST para el retardo.* Descartada; sustituida por la Gamma de #dd(5).],
      [E], [NIST#nist[tabla 18, p. 114]],
      [Ese tiempo incluye la caminata y viene de simulacros. La Gamma modela el tiempo para completar una tarea (Tema 3, diap. 17).],
    )),
    caption: [Registro de decisiones de modelado.],
    kind: table,
  ) <tab-decisiones>
]

== Derivación de la elección de salida <sec-logistica>
La tabla 1 de Sagun solo da tres puntos: la probabilidad de elegir la principal es del 39, 74 y 95 % para $R = 1/2$, $1$ y $2$. La idea inicial era interpolar entre ellos, pero eso no dice qué pasa fuera de ese rango de $R$. Una logística sí: da siempre una probabilidad entre 0 y 1, tiende a 0 cuando $R -> 0$ (la emergencia está mucho más cerca) y a 1 cuando $R -> infinity$.

Se plantea $"logit"(p) = ln(p / (1 - p)) = a + b ln R$ y se ajusta por mínimos cuadrados a los tres puntos:

#figure(
  table(
    columns: 4,
    inset: 5pt,
    align: center + horizon,
    table.header([*$R$*], [*$ln R$*], [*$p$ (Sagun)*], [*$"logit"(p)$*]),
    [$1/2$], [$-"0,693"$], [$"0,39"$], [$-"0,447"$],
    [$1$], [$0$], [$"0,74"$], [$"1,046"$],
    [$2$], [$"0,693"$], [$"0,95"$], [$"2,944"$],
  ),
  caption: [Puntos de Sagun en escala logit.],
) <tab-logit>

Como los $ln R$ son simétricos respecto a 0, la pendiente es $b = (y_3 - y_1) / (2 ln 2) approx "2,45"$ y la ordenada es la media de los $"logit"$, $a approx "1,18"$. La fórmula equivale a $"odds" = e^a R^b approx "3,26" dot R^("2,45")$: las probabilidades de elegir la principal frente a la emergencia crecen como una potencia de $R$. Reproduce 37, 77 y 95 %. Esto ha sido deribado por la IA ante una solución a los bordes dados por la interpolación.

== Limitaciones <sec-limitaciones>
- No se modela el comportamiento en grupo ni los choques y adelantamientos: los estudios lo observan, pero no hay datos para hacerlo a nivel de individuo (#dd(13, 14)).
- La dispersión del retardo (Gamma con $k = "2,3"$) es una cota alta: el tiempo del NIST incluye la caminata y viene de simulacros. El ajuste es por momentos, sin contraste de bondad, y la media de 101 s sale de un único edificio (#dd(5)).
- La fórmula logística de elección de salida es una deducción generada por IA a partir de tres puntos, y se apoya en oficinas de una o dos plantas (#dd(10)).
- La constante 1,4 m/s de la velocidad en planta está pendiente de verificar en el SFPE Handbook (#dd(8)).
- No se modelan las rachas de salida por la puerta (Hawkes) (#dd(17)).
- La estructura de la planta como grafo es una hipótesis de diseño sin planos reales con resultados con los que contrastarla (#dd(2)).
- Dentro de cada sala se anda en línea recta, sin muebles ni obstáculos, y cada puerta está en el centro de la pared común de sus dos salas (#dd(2, 7)).



= Parte III: Cambios respecto al modelado inicial
Esta parte recoge qué ha cambiado respecto al modelado inicial y, sobre todo, qué nos hizo darnos cuenta y cambiarlo. En cada apartado, las citas muestran lo que decía antes; la justificación de lo que hay ahora está en el registro de decisiones (Parte II). Los cambios que responden a un mismo motivo se agrupan bajo un solo título, aunque toquen varios apartados. La línea «Afecta a» enlaza con el lugar donde ya está aplicado.

== De un rectángulo a un grafo <cambio-grafo>
#antes[Entrada: $N_f$, $N_p$, dimensiones de la planta $L times A$, posiciones de las dos salidas, $ell$, $p_"princ"$, factor de penalización $f_"princ" = "1,2"$, $v_0$, $mu$, $alpha$ y $beta$.]
#antes[El tamaño de las plantas y el número de habitaciones vendrá dado por el usuario final, pero las rutas que siguen las personas en el modelo serán en línea recta, por lo que el tiempo vendrá dado por esa línea hacia la salida.]
#antes[Posición en la planta: uniforme en el rectángulo de la planta.]
#antes[Camina en línea recta hasta la entrada de la escalera de la salida elegida. Su velocidad baja si hay mucha densidad de gente en la planta.]
*Qué nos hizo cambiar.* Al plantearnos un simulador que parta de la estructura detallada de los planos, vimos que un rectángulo con rutas en línea recta no permite hablar de habitaciones, pasillos ni puertas, ni calcular la densidad por zona. De ahí salió el grafo, y el resto cambió en cadena: el edificio pasa a describirse con la altura $h$ (de ella sale $ell$), el ancho de puerta $W$ y el grafo de cada planta; las personas aparecen en habitaciones y no en un punto cualquiera del rectángulo; y el camino pasa a ser el más corto (Dijkstra), ya no una recta. Los parámetros de penalización y de Hawkes dejan de ser entrada (ver los cambios de elección de salida y de congestión más abajo).
#afecta(dd(1, 2, 3, 7), [@sec-modelo], [@tab-elementos])

== La velocidad pasa a depender del nodo <cambio-velocidad>
#antes[$v = v_0 (1 - "0,266" D)$ si $D > "0,54"$ pers/m², y $v = v_0$ si no, con $v_0 = "1,2"$ m/s y $D$ la densidad de la planta.]
#antes[Hay cinco tipos de sucesos.]
#antes[Llegada a la puerta: reloj $= R_i + d_i / v_i + t_"esc,i"$. Salida por la puerta: reloj $>=$ instante de la siguiente salida de Hawkes.]
*Qué nos hizo cambiar.* Con nodos, la densidad se calcula por nodo y cambia con el tiempo, y un único $v_i$ fijado al terminar la reacción dejaba de ser coherente. Por eso se añade el suceso _Llegada a nodo_, que recalcula $D$ y $v$ en cada paso de la ruta, y el tiempo hasta la puerta pasa a ser la suma de los tramos. Al reescribir la fórmula vimos además que era discontinua: justo por encima de $D = "0,54"$ daba unos $"1,03"$ m/s, un salto de casi un 14 % desde $"1,2"$ m/s. Con 1,4 en el término lineal es continua#nist[ec. 1, p. 34 y ec. 25, p. 111]; queda pendiente verificar ese 1,4.
#afecta(dd(8), [@tab-sucesos], [@sec-descripcion (paso 4)])

== El retardo deja de ser fijo y desaparecen las acciones previas <cambio-retardo>
#antes[Retardo de reacción: determinista dado $K$, $R = 108 + 58 K$ s.]
#antes[... y cada acción suma 58 s de _delay_.]
#antes[Como hemos dicho que omitimos la interacción por grupos nos quedamos con que cada persona al sonar una alarma tiene un: 46 % de coger sus cosas, 16 % de llamar a alguien y 6 % de apagar el ordenador.]
*Qué nos hizo cambiar.* Primero, un retardo determinista metía en el sistema una uniformidad que no existe en la realidad: no todos tardan siempre lo mismo. El NIST mide una desviación de unos 116 s sobre una media de unos 177 s#nist[tabla 18, p. 114], y un valor fijo solo se recomienda cuando la variabilidad es pequeña (Tema 3, diap. 38). Para dar variabilidad, el retardo pasó a ser una Gamma. Al revisar a Averill y a Galea aparecieron además tres acciones más (hablar con otros, ayudar a otros, buscar a alguien) con sus frecuencias#averill[diap. 25], y con las seis acciones el retardo medio subía de unos 147 s a unos 218 s según nuestras cuentas.

Segundo, esa cifra nos pareció demasiado alta y al contrastarla con otras fuentes vimos que tenía dos problemas. Los 108 s y los 58 s por acción vienen de Galea, que estudia el 11-S: mide desde el impacto y no desde una alarma, usa el extremo superior de cada intervalo de tiempo y tiene muestras de 11, 6 y 2 personas#galea[tabla V, p. 513]. Y los simulacros con alarma en oficinas y tiendas que recoge el NIST dan medias de 25 a 141 s#nist[tabla 1, pp. 10-12], por debajo de lo que salía. Además, esos retardos ya incluyen las acciones previas (en Purser y Raggio la gente recogió sus cosas y la media fue de 46 s), así que sumar un coste por acción las contaba dos veces. Por eso se eliminaron las acciones y el coste por acción, y la media pasó a ser la de Gwynne (2007) en una oficina de 4 plantas con alarma, 101 s, que es la más parecida a un edificio genérico. Se conserva el $k$ del NIST, aunque es una cota alta de la dispersión.

El comportamiento en grupo se observa en los estudios, pero seguimos sin datos para modelarlo a nivel de individuo: solo recogemos su efecto, de forma implícita, en el retardo.
#afecta(dd(4, 5, 6, 13, 18), [@tab-elementos])

== Elección de salida y penalización del 20 % <cambio-salida>
#antes[La probabilidad de que una entidad elija la puerta conocida (en nuestro caso lo simplificaremos a la principal) antes que la de emergencia es del 70 %.]
#antes[La salida principal se comporta de la misma forma que la salida de emergencia pero se le añade una penalización de en el orden de un 20 % más.]
*Qué nos hizo cambiar.* Un 70 % fijo ignora que la preferencia depende de la distancia relativa a cada salida. La primera idea fue interpolar entre los porcentajes de Sagun según esa distancia, pero daba problemas en los extremos, fuera del rango de la tabla; por eso se pasó a una logística ajustada a sus tres puntos (deducción generada por una IA, explicada en @sec-logistica). Al modelar mejor la elección vimos que la penalización del 20 % ya no hacía falta: el +20 % de Sagun sale de un reparto desequilibrado entre salidas#sagun[tabla 4, p. 457], no de un retardo de la puerta, y el artículo no separa cuánto se debe a la distancia y cuánto al atasco. Cuando mucha gente vaya por la principal sin ser su puerta más cercana, la distancia y la cola ya actuarán como penalización. Es una hipótesis que habrá que comprobar.
#afecta(dd(10, 11))

== La congestión se cuenta una sola vez: escalera y puertas <cambio-congestion>
#antes[Modelar las escaleras como una cola de prioridad donde a mayor altura esté una persona más tarde en salir y va bajando con el tiempo.]
#antes[Escalera: longitud $f dot ell$, velocidad Normal(0,44; 0,19).]
#antes[No vamos a modelar un sistema de físicas, en su lugar usaremos los datos que nos da el documento para simular la distribución de agrupamiento en una puerta.]
#antes[Cada puerta guarda la historia de sus instantes de salida $t_j$ y su intensidad es $lambda(t) = mu + sum_(t_j < t) alpha e^(-beta (t - t_j))$, con $mu = "0,14"$, $alpha = "0,38"$ y $beta = "0,57"$. El siguiente instante de salida se genera por _thinning_ de Ogata.]
*Qué nos hizo cambiar.* Al hacer que la velocidad dependa de la densidad (cambio anterior), el agrupamiento ya queda recogido; mantener la cola en la escalera o las rachas de Hawkes en las puertas habría penalizado dos veces. En la escalera, la velocidad medida por el NIST ($"0,44" plus.minus "0,19"$ m/s, rango 0,07-1,7) ya incluye el atasco medio#nist[tabla 5, p. 63], así que no tiene cola propia y el tiempo se calcula directamente. En las puertas, revisando Hawkes vimos además que sus parámetros vienen de una tabla de tiempos de recorrido de escalera, no de salidas por puerta, y que el propio informe avisa de que su significado físico es menos claro#nist[tabla 13, p. 90; sec. 5.7, nota 27]. El flujo de la puerta pasa así de un proceso estocástico a un servidor de tiempo constante tomado de mediciones directas en puertas: mediana de 1,03 personas/s por metro de ancho#vtt[sec. 4.5, p. 28]. Ese tiempo se aplica a todas las puertas, también a las interiores: cada sala es un servidor con un canal por puerta, y el ancho de las puertas fija con qué frecuencia sale la gente de ella.
#afecta(dd(9, 12, 17), [@tab-elementos], [@tab-sucesos])

== Consecuencias en la entidad, el estado y las condiciones iniciales <cambio-modelo>
#antes[Atributos: posición $(x, y)$, distancia $d_i$, velocidad en planta $v_i$, nº de acciones previas $K$. Estado: personas moviéndose en cada planta, historia de salidas de cada puerta. Condiciones iniciales: historias de salida vacías.]
*Qué nos hizo cambiar.* No es un cambio nuevo, sino la suma de los anteriores: ya no hay posición $(x, y)$ ni un $v_i$ único, el estado cuenta personas por nodo, desaparece la historia de salidas y también el número de acciones previas $K$. Se añaden además las filas de habitación/pasillo y conexión a la tabla de elementos.
#afecta([@sec-modelo], [@tab-elementos], [@tab-variables], [@sec-condiciones])

== Cruzar una sala cuesta su recorrido real <cambio-distancias>
#antes(de: [versión anterior del documento])[Conexión: paso, con longitud $L$ en metros, o puerta, de 0 m y con ancho $W$.]
#antes(de: [versión anterior del documento])[Camino por la planta: el más corto (Dijkstra) hasta la salida elegida; su longitud es la suma de las longitudes de las conexiones.]
#antes(de: [versión anterior del documento])[Llegada a nodo: si la siguiente conexión es una puerta, entra en su cola (y la cruza si está libre). Si es un paso, lee el área $A$ del nodo y la longitud $L$, calcula $v(D)$ y programa la siguiente Llegada a nodo en reloj $+ L / v$.]
*Qué nos hizo cambiar.* Al ver la evacuación dibujada sobre el plano nos preguntamos si las habitaciones no tenían un área que recorrer: en el modelo, cruzar una sala no costaba tiempo. Solo se andaba en los pasos; una puerta medía 0 m, así que salir de un despacho de 6 × 6 m o atravesar un nodo entero era instantáneo y la sala solo servía para calcular la densidad. Peor aún, la sala de reuniones del edificio de ejemplo tenía dos puertas de 0 m, una a cada tramo del pasillo, y se convertía en un atajo gratis entre esos dos tramos: Dijkstra prefería atravesarla antes que recorrer el paso de 8 m que los unía. Por eso la distancia pasa a medirse sobre el plano: cada conexión está en el centro de la pared común de sus dos salas, dentro de cada nodo se anda en línea recta (del centro de la habitación a la puerta, de puerta a puerta y de la puerta al centro del rellano) a la velocidad $v(D)$ de ese nodo, y Dijkstra trabaja sobre esos puntos. Así la sala de reuniones cuesta su recorrido real, el pasillo puede ser un único nodo y el paso queda como una abertura con un largo extra opcional. Con ello hay un suceso nuevo, el Fin de tramo, y la Llegada a nodo pasa a ser llegar al punto de entrada del nodo siguiente.
#afecta(dd(2, 7), [@tab-elementos], [@tab-variables], [@tab-sucesos], [@sec-sucesos])

== Pregunta principal y experimentos <cambio-experimentos>
#antes[¿Cuánto cambia el tiempo si todos usan la salida principal (frente al reparto 70/30)?]
#antes[¿Importa que las salidas por la puerta sean en rachas, o bastaría un flujo constante con la misma media? (E5: Hawkes frente a Poisson con la misma intensidad media.)]
#antes[E2: $p_"princ" in {0; "0,3"; "0,5"; "0,7"; "0,9"; 1}$.]
*Qué nos hizo cambiar.* Dos cosas. Primero, $p_"princ"$ ya no es un parámetro sino una función de $R$, y sin Hawkes no tiene sentido comparar rachas con Poisson, así que esas preguntas dejan de tener sentido tal como estaban. Segundo, al repasar el conjunto nos dimos cuenta de que el modelo es un ensamblaje de fuentes distintas que dábamos por coherentes entre sí sin haberlo comprobado. La pregunta principal pasa a ser si el simulador reproduce de forma realista el tiempo de salida de un edificio dada su estructura, y las pruebas concretas quedan por definir.
#afecta([@sec-pregunta], [@sec-experimentos])

== Papel de las fuentes <cambio-fuentes>
#antes[Con simulaciones en EXODUS, que todos usen la puerta principal alarga la evacuación en torno a un 20 %. (Además, el estudio de Kuligowski 2010 respaldaba el 70 % de puerta principal.)]
*Qué nos hizo cambiar.* Al cambiar los parámetros, cada fuente pasó a tener otro papel. Se añaden a la lista Galea (ya citado en el texto, pero ausente de ella) y VTT 2562, que aporta el flujo de las puertas. El +20 % de Sagun ya no se interpreta como retardo de la puerta, y Kuligowski 2010 queda como contexto porque su 70 % y su espera de 10,4 min ya no intervienen. Sagun se mantiene, con otro papel: la elección de salida. Averill y Galea quedan como contexto, porque sus porcentajes de acciones previas y su coste por acción ya no fijan ningún parámetro; la media del retardo pasa a salir de Gwynne (2007), recogido por el NIST.
#afecta([@sec-intro])


= Parte IV: Implementación
Esta parte describe *cómo* está programado el modelo de la Parte I. Cada decisión del registro (Parte II) aparece aquí en el punto del código donde se aplica, con su referencia «D1», «D2»….

== Diseño
El programa se divide en tres capas con una dependencia en un solo sentido: la *interfaz* solo lee lo que produce la *simulación*, y esta solo usa el *modelo*. El modelo no sabe que existe una ventana, así que se puede ejecutar sin interfaz (`--sin-interfaz`) y obtener exactamente los mismos tiempos.

#figure(
  table(
    columns: (auto, 2fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Capa*], [*Módulos*], [*Responsabilidad*]),
    [Modelo], [`config`, `entitys`, `resources` y `system` (en `model`)], [Lee y valida el edificio, define la persona, las puertas y la lista de sucesos, y ejecuta una réplica (`Building`).],
    [Simulación y resultados], [`simulation`, `result`], [Avanza un `Building` y guarda una instantánea por segundo para la animación; calcula las métricas de una réplica y las escribe en el CSV.],
    [Interfaz], [`interface` y sus submódulos `building3d`, `floor_graph`, `camera`, `hover` y `settings`], [Reproduce las instantáneas con macroquad: vista 3D del edificio, plano de cada planta, cámara, tarjetas de información al pasar el ratón y menú de ajustes de los parámetros.],
  ),
  caption: [Capas del programa y módulos de cada una.],
) <tab-capas>

=== Clases <sec-clases>
Los diagramas se generan con el paquete _sourcecraft_ a partir del código fuente. Como el paquete no admite ficheros grandes (Typst limita las iteraciones de un bucle), el script `docs/gen-uml.py` extrae de cada `.rs` un esqueleto sin comentarios, pruebas ni cuerpos de función en `docs/uml/`; hay que volver a ejecutarlo si cambian las firmas o los campos. Las flechas las infiere el paquete según la propiedad del campo: *composición* si la estructura posee el valor (`T`, `Vec<T>`, `Option<T>`), *agregación* si lo toma prestado (`&T`) y *dependencia* si solo aparece en parámetros de métodos. El crate no define traits propios: solo implementa los de la librería estándar (`Ord`, `PartialOrd`, `PartialEq`, `Eq` para el elemento de la lista de sucesos) y deriva `Deserialize`, `Clone` o `Debug`, así que no hay relaciones de herencia ni de implementación que dibujar.

==== Modelo
La clase central es `Building`: posee el plano (`FloorPlan`), las personas, las puertas y la lista de sucesos, y es la única que modifica el estado.

#let src-config = read("uml/config.rs")
#let src-modelo = (
  read("uml/entitys.rs"),
  read("uml/resources.rs"),
  read("uml/system.rs"),
).join("\n\n")

#figure(
  source-diagram(src-config, grammar: "rust", max-height: 10cm),
  caption: [Diagrama de clases de la configuración (`model/config.rs`).],
) <fig-clases-config>

#figure(
  source-diagram(src-modelo, grammar: "rust", max-height: 14cm),
  caption: [Diagrama de clases de la ejecución de una réplica (`entitys.rs`, `resources.rs`, `system.rs`).],
) <fig-clases-modelo>

#figure(
  table(
    columns: (auto, 1fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Tipo*], [*Fichero*], [*Papel*]),
    [`FloorPlan`], [`config.rs`], [Edificio ya validado: plantas, personas por planta, altura, semilla, réplicas, parámetros, nodos y conexiones de la planta tipo y los rellanos de las dos escaleras.],
    [`Parameters`], [`config.rs`], [Los 17 parámetros del modelo con sus valores por defecto (retardo, logística, velocidades, flujo de puerta…). Se pueden sobrescribir en `[parametros]`.],
    [`NodeTemplate`, `ConnectionTemplate`], [`config.rs`], [Habitación o pasillo (con área $A$) y conexión (puerta de ancho $W$ o paso de longitud $L$) del grafo de la planta (#D(2)).],
    [`Person`], [`entitys.rs`], [La única entidad (@sec-modelo): planta, habitación inicial, retardo $R_i$, $d_P$, $d_E$, $p_"princ"$, salida, ruta, tiempo de escalera e instantes de llegada y salida.],
    [`Location`], [`entitys.rs`], [Dónde está la persona (reaccionando, en cola, cruzando, caminando, en escalera, fuera). Las variantes con inicio y fin permiten a la interfaz interpolar su posición.],
    [`Door`], [`resources.rs`], [Canal de capacidad 1 con cola FIFO (`VecDeque`) y tiempo de paso $s = 1/("1,03" dot W)$ (#D(12)). Puede ser interior o de la calle.],
    [`Event`, `EventQueue`], [`resources.rs`], [Los cinco sucesos programados y la lista de sucesos (`BinaryHeap` ordenado por instante y, a igual instante, por orden de programación).],
    [`Building`], [`system.rs`], [Una réplica: posee plano, personas, puertas, ocupación de cada nodo, lista de sucesos, reloj, evacuados, $T_95$ y $T_100$.],
  ),
  caption: [Tipos principales del modelo.],
) <tab-tipos-modelo>

==== Simulación y resultados
`Simulation` envuelve un `Building` y le añade una instantánea (`SimulationFrame`) por cada segundo simulado. `SimulationResult` se calcula a partir de un `Building` terminado, tanto si viene de `Simulation` como de `run_headless`.

#let src-sim = (
  read("uml/simulation.rs"),
  read("uml/result.rs"),
).join("\n\n")

#figure(
  source-diagram(src-sim, grammar: "rust", max-height: 10cm),
  caption: [Diagrama de clases de simulación y resultados (`simulation.rs`, `result.rs`).],
) <fig-clases-sim>

==== Interfaz
Las estructuras de la interfaz solo guardan estado de presentación (vista actual, cámara, reproducción, qué hay bajo el ratón) y toman prestado el edificio y la instantánea a dibujar (`Scene`), nunca los modifican.

#let src-interfaz = (
  read("uml/interface.rs"),
  read("uml/hover.rs"),
  read("uml/settings.rs"),
).join("\n\n")
#let src-vistas = (
  read("uml/camera.rs"),
  read("uml/building3d.rs"),
  read("uml/floor_graph.rs"),
).join("\n\n")

#figure(
  source-diagram(src-interfaz, grammar: "rust", max-height: 14cm),
  caption: [Diagrama de clases del bucle de la interfaz, las tarjetas y el menú de ajustes (`interface.rs`, `hover.rs`, `settings.rs`).],
) <fig-clases-interfaz>

#figure(
  source-diagram(src-vistas, grammar: "rust", max-height: 14cm),
  caption: [Diagrama de clases de las vistas (`interface/camera.rs`, `building3d.rs`, `floor_graph.rs`).],
) <fig-clases-vistas>

=== Relación entre capas <sec-relacion-capas>
`main` construye el `FloorPlan`, crea un `Building` por réplica y lo pasa a `Simulation` (réplica 0, para la animación) o a `run_headless` (el resto). Cada `Building` terminado se convierte en un `SimulationResult`. La interfaz recibe la `Simulation` de la réplica 0 y solo lee sus instantáneas.

#figure(
  text(size: 8pt, diagram(
    spacing: (12mm, 10mm),
    node-inset: 6pt,
    edge-stroke: 0.7pt,
    node((0, 0), align(center)[`edificio.toml`], name: <toml>, shape: fletcher.shapes.rect, ..nd2),
    node((1, 0), align(center)[`FloorPlan` \ (`config`)], name: <plan>, ..nd),
    node((2, 0), align(center)[`Building` \ (`system`)], name: <bld>, ..nd),
    node((3, 0), align(center)[`Simulation` / \ `run_headless`], name: <sim>, ..nd),
    node((3, 1), align(center)[`SimulationResult` \ (`result`)], name: <res>, ..nd),
    node((4, 0), align(center)[`interface`], name: <ui>, ..nd),
    node((4, 1), align(center)[`resultados.csv`], name: <csv>, shape: fletcher.shapes.rect, ..nd2),
    edge(<toml>, <plan>, "->", []),
    edge(<plan>, <bld>, "->", []),
    edge(<bld>, <sim>, "->"),
    edge(<sim>, <res>, "->", [réplica terminada]),
    edge(<sim>, <ui>, "->", [instantáneas]),
    edge(<res>, <csv>, "->"),
  )),
  caption: [Flujo entre las capas del programa. En amarillo, los datos; en verde, el código.],
) <fig-capas>

== Decisiones tecnológicas
Para la implementación de la simulación vamos a usar *Rust*. Se ha elegido por mera familiaridad con el lenguaje y simplicidad del proyecto. Las dependencias (`code/Cargo.toml`, edición 2024) son pocas:

- *`rand` y `rand_distr`*: generador de números aleatorios (`StdRng` con semilla) y las distribuciones Gamma y Normal del retardo y de la velocidad en escalera (#dd(5, 9)).
- *`serde` y `toml`*: lectura de `edificio.toml`. Se rechazan los campos desconocidos (`deny_unknown_fields`) para que un error tipográfico no pase inadvertido.
- *`macroquad` (con `miniquad`)*: ventana, dibujo 2D y la vista 3D ortográfica. Se eligió por ser pequeña y no necesitar un motor gráfico.

La simulación *no usa ninguna librería de simulación de sucesos discretos*: la lista de sucesos es un `BinaryHeap` propio (`EventQueue`) y el reloj salta de un suceso al siguiente, el esquema de la @fig-flujo.

== Estructura del repositorio
=== Carpetas
#figure(
  table(
    columns: (auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Ruta*], [*Contenido*]),
    [`code/`], [Crate de Rust con el simulador (`Cargo.toml`, `src/`).],
    [`docs/`], [Esta documentación (`main.typ`), la bibliografía, los recursos y el paquete local `sourcecraft/` usado para los diagramas de clases.],
    [`resultados.csv`], [Última salida del simulador.],
    [`devenv.nix`], [Entorno de desarrollo reproducible.],
  ),
  caption: [Carpetas del repositorio.],
)

=== Contenido de cada archivo
#figure(
  table(
    columns: (auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Archivo (`code/src/`)*], [*Contenido*]),
    [`main.rs`], [Punto de entrada: lee argumentos, carga el plano, lanza las réplicas, imprime el resumen, escribe el CSV y abre la ventana.],
    [`model/mod.rs`], [Declara los submódulos del modelo.],
    [`model/config.rs`], [Lectura y validación de `edificio.toml`, parámetros por defecto, Dijkstra y rutas.],
    [`model/entitys.rs`], [`Person`, `Location`, `ExitKind`, `Decision`, `QueueWait`.],
    [`model/resources.rs`], [`Door`, estadísticas, `Event` y `EventQueue`.],
    [`model/system.rs`], [`Building`: inicio de la réplica, bucle de sucesos y muestreo de las distribuciones.],
    [`simulation.rs`], [`Simulation` (con instantáneas por segundo) y `run_headless`.],
    [`result.rs`], [`SimulationResult` y escritura del CSV.],
    [`interface.rs`], [Bucle de macroquad, controles de reproducción, vistas, línea de tiempo y panel de resultados.],
    [`interface/building3d.rs`], [Vista 3D ortográfica del edificio con escaleras y puertas de la calle.],
    [`interface/floor_graph.rs`], [Plano de una planta: paredes, puertas, personas y colas de la calle.],
    [`interface/camera.rs`], [Posición de cámara, animación entre vistas, proyección y selección de planta.],
    [`interface/hover.rs`], [Qué hay bajo el puntero y las tarjetas de información con el cálculo paso a paso.],
    [`interface/settings.rs`], [Menú de ajustes: edita los 17 campos de `Parameters` (agrupados por decisión), los valida con las mismas reglas que el TOML y vuelve a simular la réplica mostrada con la misma planta y semilla. No escribe ningún archivo.],
  ),
  caption: [Contenido de cada archivo del código.],
)

== Explicación del código
=== Lectura y validación del edificio
`FloorPlan::from_config` convierte la configuración leída del TOML en un plano validado. Comprueba, entre otras cosas, que hay al menos una planta y una réplica, que las habitaciones tienen tamaño positivo y nombres únicos, que hay como máximo una habitación de cada tipo de escalera y al menos una, que una puerta no lleva longitud y un paso no lleva ancho, y que *toda habitación llega a alguna escalera*. Los parámetros que el usuario no escribe toman los valores por defecto de `Parameters`. La longitud de escalera por planta es $ell = h/(N_f - 1)$ (#D(1)).

Dijkstra trabaja sobre los puntos de conexión (el centro del tramo de pared común de dos salas), con rectas dentro de cada sala y 0 m al cruzar una puerta o el largo de un paso; el origen es el centro de la habitación y el destino, el centro del rellano. Así se obtienen $d_P$ y $d_E$ de cada persona (#D(7)).

=== Inicio de la réplica
`Building::new` ejecuta el suceso _Inicio de la simulación_. Crea una puerta interior por cada conexión de tipo puerta de cada planta y una puerta a la calle por escalera, y después recorre planta a planta y persona a persona sorteando *siempre en el mismo orden*: habitación (uniforme), retardo (Gamma), un uniforme para la salida (solo si ambas escaleras son accesibles) y velocidad en escalera (Normal truncada por rechazo). Con eso fija el tiempo de escalera $t_"esc" = f dot ell / v$ y programa un _Fin de reacción_ por persona. Como los sucesos posteriores no consumen azar, la misma semilla reproduce la misma réplica; la réplica $i$ usa la semilla base más $i$.

La probabilidad de elegir la principal sale de `main_exit_probability` (#D(10)), con tres casos límite que se ven en pantalla:

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Caso*], [*$p_"princ"$*], [*Motivo*]),
    [$d_P = 0$ y $d_E = 0$], [$1 \/ (1 + e^(-"1,18"))$], [$R = 1$ por convenio.],
    [$d_P = 0$], [1], [Ya está en la principal.],
    [$d_E = 0$], [0], [Ya está en la de emergencia: la tarjeta muestra «EMERGENCIA 100 %».],
    [Solo una escalera accesible], [1 ó 0], [No se sortea la salida.],
    [Ninguno de los anteriores], [Logística de $R = d_E / d_P$], [#D(10).],
  ),
  caption: [Cálculo de $p_"princ"$ según las distancias a cada salida.],
)

Un $d_E = 0$ solo puede darse si el centro de la habitación coincide con el del rellano y el trayecto no tiene largo; no significa que la persona esté _dentro_ de la escalera (solo se colocan personas en habitaciones). La tarjeta de la persona 23 que motivó este apartado salió con el modelo anterior, donde la distancia era solo la suma de longitudes de conexión y una habitación unida a la escalera únicamente por puertas (0 m) tenía distancia 0. Tanto $d_P$, $d_E$ y $p_"princ"$ como la salida elegida se fijan en $t = 0$ y siguen en la tarjeta cuando la persona ya ha salido («Planta: fuera»).

=== Sucesos
`Building::handle` despacha cada suceso de la lista. Hay una correspondencia directa con la @tab-sucesos (el _Fin de tramo_ es el suceso que añade el movimiento por rectas dentro de cada sala):

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Suceso del modelo*], [*Variante de `Event`*], [*Qué hace en el código*]),
    [Fin de reacción], [`ReactionEnd`], [Empieza el primer tramo recto, del centro de la habitación al punto de su primera conexión.],
    [Fin de tramo], [`LegEnd`], [Según dónde esté: baja la escalera (rellano), entra en la cola de una puerta o cruza un paso.],
    [Llegada a nodo], [`NodeArrival`], [Actualiza la ocupación del nodo que deja y del que ocupa, y empieza el siguiente tramo.],
    [Llegada a la puerta de la calle], [`StreetArrival`], [Anota $t_"ll"$ (y la llegada a la escalera si no está en planta baja) y encola a la persona en la puerta de la calle.],
    [Fin de cruce de puerta], [`DoorServiceEnd`], [Si es interior, programa la llegada al nodo del otro lado; si es de la calle, anota $t_"sal"$, suma un evacuado y marca $T_95$ y $T_100$. Después sirve a la siguiente persona de la cola.],
  ),
  caption: [Sucesos del modelo y su implementación.],
)

Cada persona recorre su ruta como una sucesión de *tramos* rectos (`start_leg`): dentro de un nodo anda a $v(D)$, con la densidad de ese nodo al empezar el tramo (#D(8)), desde el punto por el que entra hasta el punto de la siguiente conexión o, en el rellano de su escalera, hasta su centro; al acabar el tramo se dispara `LegEnd` (`leg_end`). Si está en el centro del rellano de la escalera elegida, deja el nodo y se programa un `StreetArrival` en el reloj más $t_"esc"$ (#D(9)). Si está ante una puerta, pasa por `enqueue`; si está ante un paso, lo cruza al momento (o en $"largo" / v(D)$ si lo tiene) y programa un `NodeArrival`, que empieza el siguiente tramo.

Las puertas se gestionan con `enqueue` y `start_service`: la persona entra al final de la cola FIFO y, si la puerta está libre, empieza a cruzarla de inmediato. La espera en cola es el instante de inicio del cruce menos el de entrada en la cola, y alimenta las estadísticas de la puerta (espera media y máxima, cola máxima, primera y última salida).

$T_95$ y $T_100$ no detienen la réplica: se anotan cuando el número de evacuados llega a $ceil("0,95" dot N)$ y a $N$, y el bucle termina al vaciarse la lista de sucesos.

=== Simulación, resultados e interfaz
`Simulation::step` avanza el reloj un segundo con `advance_to` y guarda una instantánea (estado de cada persona y evacuados por puerta) hasta que la réplica termina. `run_headless` hace lo mismo sin instantáneas; una prueba comprueba que ambas dan los mismos tiempos de salida.

`SimulationResult::from_building` calcula, por réplica, $T_95$, $T_100$, los tiempos medios de evacuación, reacción y espera, y por cada puerta de la calle los evacuados, su porcentaje, la espera media y máxima, la cola máxima y el flujo medio, además de los datos de cada escalera. Se escriben en `resultados.csv` con columnas `replica,metrica,elemento,valor`, más las filas `media` con la media de $T_95$ y $T_100$ entre réplicas.

La interfaz reproduce las instantáneas de la réplica 0 a 0,5×, 1×, 2× o 4×. Hay dos vistas: el edificio completo en 3D y el plano de una planta (clic en la planta o su número; Esc vuelve). Al pasar el ratón sobre una persona o puerta aparece una tarjeta con las fórmulas del modelo ya evaluadas; la tecla H activa los textos de ayuda que explican cada cálculo. Un menú de ajustes (`settings.rs`) permite editar los 17 parámetros de `Parameters`: al aplicar se validan con las reglas del TOML (`FloorPlan::with_params`) y se vuelve a simular la réplica mostrada con la misma planta y semilla, sin escribir ningún archivo. Es la tarjeta de la que salió el caso de la persona 23 descrito arriba.

== Compilación y ejecución
Desde `code/`:

```sh
cargo run --release                     # edificio.toml del directorio actual, con ventana
cargo run --release -- ruta/plano.toml  # otro plano
cargo run --release -- --sin-interfaz   # solo resumen y CSV
```

El primer argumento que no empieza por `--` es la ruta del plano. Si no se da, se busca `./edificio.toml`, y si tampoco existe se usa un edificio de ejemplo (5 plantas con 30 personas por planta, semilla 2026) incluido en el binario, avisando por pantalla. Con varias réplicas, la animación muestra la réplica 0. El entorno de desarrollo se levanta con `devenv shell`.

La documentación se compila desde la raíz del repositorio, porque `main.typ` lee los esqueletos de `docs/uml/`:

```sh
python3 docs/gen-uml.py                 # regenera docs/uml/*.rs desde el código
typst compile --root . docs/main.typ
```

== Ejecuciones realizadas
#pendiente[Se rellenará cuando se fije el edificio de prueba y las réplicas (ver @sec-experimentos).]

== Resultados
#pendiente[Se rellenará con la salida de `resultados.csv` de las ejecuciones anteriores.]

== Comparación con el estudio
#pendiente[Comparación de $T_95$ con el NIST (@sec-pregunta); depende de las ejecuciones y los resultados.]


= Conclusiones y trabajo futuro

#bibliography("bibliografia.yml", title: "Referencias", style: "chicago-notes")
