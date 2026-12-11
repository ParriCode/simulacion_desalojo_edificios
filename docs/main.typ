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
// Las tablas largas pueden partirse entre páginas
#show figure.where(kind: table): set block(breakable: true)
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
      #link("https://github.com/ParriCode/simulacion_desalojo_edificios")[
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

Ningún estudio da por sí solo todo lo que necesitamos, así que el modelo es un ensamblaje de varias fuentes: de unas sale el comportamiento en la escalera, de otras el retardo antes de moverse, la elección de salida o el flujo por las puertas. Hemos supuesto que, juntas, siguen coincidiendo con la realidad, y esa suposición es lo primero que hay que comprobar. Nos basamos en seis estudios:

- *Kuligowski et al. (NIST, 2015).* Simulacros grabados en 14 edificios de hasta 62 plantas#nist[Resumen ejecutivo; tabla 4; sec. 4.1.5, 4.3 y 4.4]. Aporta la velocidad en escalera, la forma del retardo y la velocidad en planta, y recoge retardos medios de otros simulacros, entre ellos el de Gwynne (2007), de donde sale la media del retardo#nist[sec. 2.1 y tabla 1, pp. 10-12].
- *Kuligowski (2010).* Incendio real de 2008 en un edificio de oficinas de 32 plantas, con 375 cuestionarios#kul10[p. 5 y 6; tabla 1, p. 6]. Queda como contexto.
- *Averill (2005).* Entrevistas a supervivientes del 11-S sobre las acciones previas a la evacuación#averill[diap. «Collection of First Person Accounts», «Building Population» y 25]. Queda como contexto (#dd(4)).
- *Galea et al. (2012).* Estudio británico del 11-S; su tiempo de respuesta según las tareas previas#galea[tabla V, p. 513] se estudió como retardo base y se descartó (#dd(5, 6)).
- *Sagun et al. (2013).* Qué salida elige la gente en tres oficinas#sagun[sec. 3.2.1, 4.1.4 y figura 7]: la probabilidad de elegir la principal según la distancia relativa#sagun[tabla 1, p. 455] y el aumento del 20 % del tiempo cuando todos usan la principal#sagun[sec. 4.3 y tabla 4].
- *Rinne et al. (VTT, 2010).* Evacuaciones en Finlandia, de donde sale el flujo por las puertas#vtt[sec. 4.5, p. 28].

=== Pregunta principal <sec-pregunta>
#align(center)[#grid(columns: (80%))[#text("¿Puede un simulador construido a partir de varias fuentes determinar de forma realista el tiempo de salida de un grupo de personas, dada la estructura detallada de un edificio?", size: 15pt)]]

La medida de salida es $T_95$, el instante en que ha salido el 95 % de las personas: el último 5 % tarda mucho más y alargaría el resultado cuando la mayoría ya ha salido. El NIST ya da tiempos de evacuación#nist[sec. 5.6.5 y tabla 19], pero no modela lo que pasa antes de entrar en la escalera ni la elección de salida; esperamos acercarnos más a la realidad, y eso también hay que comprobarlo (@sec-experimentos).

== Descripción general del sistema <sec-descripcion>
Simulamos el desalojo de un edificio de oficinas de varias plantas desde que suena la alarma. Cada planta está formada por habitaciones y pasillos unidos por puertas o aberturas, y el edificio tiene dos salidas, la principal y la de emergencia, cada una con su escalera y su puerta a la calle.

Cuando suena la alarma, cada persona está en su puesto. Tarda un rato en reaccionar (recoge sus cosas, avisa a alguien…), decide por qué salida irse según lo cerca que tenga cada una y recorre la planta hasta la escalera. Por el camino anda más despacio cuanto más llena está la sala, y en las puertas espera si hay alguien cruzando. Después baja la escalera y sale a la calle. El desalojo termina cuando ha salido la última persona.

== Tipo de modelo y de sus elementos <sec-modelo>
Es una simulación de *sucesos discretos* y *terminal*: empieza con la alarma y acaba cuando sale la última persona, sin periodo de calentamiento. Se sigue un enfoque *orientado a procesos*: se describe el recorrido de una persona cualquiera (@sec-recorrido) y después se traduce a sucesos (@sec-sucesos). Cada elemento del sistema es de uno de estos tipos:

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Elemento*], [*Tipo*], [*Qué representa*]),
    [Persona], [Entidad (la única)], [Quien desaloja el edificio. Se crea al sonar la alarma y abandona el sistema al cruzar la puerta a la calle.],
    [Alarma], [Origen de entidades], [Crea a todas las personas a la vez en $t = 0$ y las coloca en las habitaciones.],
    [Reacción], [Retardo sin cola], [Tiempo antes de ponerse en marcha. Todas reaccionan a la vez.],
    [Elección de salida], [Punto de decisión aleatorio], [Principal o emergencia, según la distancia relativa a cada una.],
    [Habitación, pasillo o rellano], [Servidor con $c$ canales y cola común FIFO], [Sus canales son sus puertas. Hasta la puerta se anda sin ocupar canal; el servicio es cruzarla.],
    [Puerta], [Canal de capacidad 1], [Une dos salas y sirve en los dos sentidos, con un solo estado libre/ocupado.],
    [Paso], [Camino sin canal], [Abertura que se cruza sin cola.],
    [Escalera], [Retardo sin cola], [Tiempo de bajada, calculado directamente.],
    [Puerta a la calle], [Servidor de 1 canal con cola FIFO], [Al pie de cada escalera.],
    [Exterior], [Salida del sistema], [Registra el instante de salida de cada persona.],
  ),
  caption: [Elementos del modelo y tipo al que pertenece cada uno.],
) <tab-elementos>

Cada sala funciona como una heladería: el mostrador es la sala, con una sola cola, y cada puerta es un empleado que atiende a una persona a la vez. Como cada persona sale por la puerta que marca su ruta, no tienen por qué estar ocupados todos los canales; quien tiene su puerta ocupada conserva su puesto en la cola y pasa el siguiente (#D(12)).

La persona tiene como atributos su planta $f$, su habitación inicial, su retardo $R_i$, las distancias $d_P$ y $d_E$ a las dos salidas, la probabilidad $p_"princ"$ con que se sorteó su salida, la salida elegida, su ruta, su tiempo de escalera $t_"esc,i"$ y los instantes de llegada a la puerta de la calle $t_"ll,i"$ y de salida $t_"sal,i"$. Todos salvo los dos últimos quedan fijados al empezar la réplica.

=== Variables del modelo <sec-variables>
#figure(
  table(
    columns: (auto, 2fr, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Tipo*], [*Variables*], [*Naturaleza*]),
    [Entrada], [- $N_f$ y $N_p$,
      - planta tipo: rectángulo de cada sala, conexiones entre salas con pared común, anchos $W$ de las puertas (0,8 m por defecto) y largo extra opcional de los pasos,
      - escalera: altura entre plantas $h_p$ y, si se conocen, contrahuella máxima $c$, huella $H$ y ancho $w$,
      - semilla y número de réplicas], [Los fija el usuario en `edificio.toml`],
    [Parámetros], [Los de @tab-dist y @tab-funciones (retardo, logística, velocidades, flujo de puerta) y el perfil de escalera por defecto de cada país], [Ajustables en la configuración],
    [Entrada aleatoria], [Habitación inicial, retardo, salida elegida y velocidad en escalera (@tab-dist)], [Aleatorias],
    [Estado], [Reloj; personas en cada nodo; cola común de cada sala y de cada puerta a la calle; quién ocupa cada canal y hasta cuándo; evacuados], [Dependen de su valor anterior],
    [Acumuladores], [Por sala y por puerta a la calle: atendidos, suma y máximo de las esperas y cola máxima. Por puerta: personas que la cruzan, tiempo ocupada, primer inicio y último fin de servicio], [Se inician a 0],
    [Salida], [$T_95$ y $T_100$; por puerta a la calle, porcentaje de personas, espera media, cola máxima y flujo medio; por sala, cola máxima y espera media y máxima; por puerta interior, atendidos, tiempo ocupada y flujo medio], [Aleatorias],
  ),
  caption: [Variables de entrada, estado y salida del modelo.],
) <tab-variables>

La salida principal del estudio es $T_95$ de cada réplica; las demás se recogen porque es mejor registrar más medidas de las necesarias que quedarse sin datos.

== Distribuciones y funciones <sec-dist>
Aquí se reúnen todas las distribuciones y fórmulas del modelo; el resto del documento las cita por su nombre. De dónde sale cada valor está en la decisión indicada (Parte II).

#figure(
  table(
    columns: (auto, auto, 1fr, auto),
    inset: 5pt,
    align: left + horizon,
    table.header([*Variable*], [*Distribución*], [*Parámetros*], [*Decisión*]),
    [Habitación inicial], [Uniforme discreta], [$P = 1 / N_h$, con $N_h$ las habitaciones de la planta], [#D(3)],
    [Retardo $R_i$], [Gamma], [$k = "2,3"$, $theta = 101 / "2,3" approx "43,9"$ s (media 101 s, desviación $approx 67$ s)], [#D(5)],
    [Salida elegida], [Bernoulli], [Principal con probabilidad $p_"princ"(rho)$ (@tab-funciones)], [#D(10)],
    [Velocidad en escalera $v$], [Normal truncada (rechazo)], [$mu = "0,51"$, $sigma = "0,18"$, en $["0,07"; "1,7"]$ m/s (media armónica 0,44 m/s)], [#D(9)],
  ),
  caption: [Distribuciones de probabilidad de las variables aleatorias de entrada.],
) <tab-dist>

#figure(
  table(
    columns: (auto, 1fr, auto),
    inset: 5pt,
    align: left + horizon,
    table.header([*Función*], [*Fórmula*], [*Decisión*]),
    [Velocidad en planta], [$v(D) = "1,2"$ m/s si $D <= "0,54"$ pers/m², y $"1,4"(1 - "0,266" D)$ si no, con un mínimo de 0,1 m/s. $D$ = personas en el nodo / área del nodo.], [#dd(8)],
    [Tramo dentro de una sala], [$d / v(D)$, con $d$ la recta desde el centro de la habitación o el punto de entrada hasta la siguiente conexión (o el centro del rellano) y $v(D)$ la de la sala al empezar el tramo.], [#dd(2, 7)],
    [Cruce de una puerta], [$s = 1 / ("1,03" dot W)$; con $W = "0,8"$ m, $s approx "1,21"$ s. Un paso no tiene cruce: solo su largo extra, a $v(D)$.], [#dd(12)],
    [Probabilidad de la principal], [$p_"princ"(rho) = 1 / (1 + e^(-("1,18" + "2,45" ln rho)))$, con $rho = d_E / d_P$ y $d_P$, $d_E$ los caminos más cortos hasta cada rellano.], [#dd(7, 10)],
    [Recorrido de escalera por planta], [$ell = n sqrt((h_p / n)^2 + H^2) + pi w$, con $n = ceil(h_p / c)$. Perfil español por defecto ($c = "17,5"$ cm, $H = 28$ cm, $w = 1$ m, $h_p = "3,5"$ m): $ell approx "9,75"$ m.], [#dd(1)],
    [Tiempo de escalera], [$t_"esc" = f dot ell / v$, con $f$ las plantas a bajar (0 en la planta baja).], [#dd(9)],
    [Marca de $T_95$], [Instante en que sale la persona número $ceil("0,95" dot N)$, con $N = N_f dot N_p$.], [—],
  ),
  caption: [Funciones deterministas del modelo.],
) <tab-funciones>

== Recorrido de una persona <sec-recorrido>
El edificio tiene $N_f$ plantas iguales con $N_p$ personas cada una. Cada planta es un grafo cuyos nodos son las habitaciones, los pasillos y los rellanos de las dos escaleras, todos rectángulos; cada conexión, puerta o paso, está en el centro de la pared que comparten dos salas (#D(2)). En la planta baja, cada rellano da a su puerta a la calle. Desde que suena la alarma, una persona cualquiera:

+ *Aparece en su puesto.* En $t = 0$ está en una habitación de su planta, elegida al azar (@tab-dist).
+ *Elige su salida.* También en $t = 0$ se calculan sus dos caminos más cortos, desde el centro de su habitación hasta el centro de cada rellano, y con ellos se sortea la salida (@tab-funciones). La ruta queda fijada para toda la réplica (#dd(7, 10)).
+ *Reacciona.* Espera su retardo (@tab-dist), que ya incluye las acciones previas como recoger sus cosas (#D(4)).
+ *Recorre la planta.* En cada sala de su ruta anda en línea recta hasta la siguiente conexión, a la velocidad que marca la densidad de esa sala, sin ocupar ningún canal. Si es un paso, lo cruza sin esperar. Si es una puerta, se pone en la cola común de la sala y, cuando su puerta está libre, la cruza y pasa a la sala siguiente (@tab-funciones).
+ *Baja la escalera.* En su rellano anda hasta el centro y baja las plantas que le quedan, sin cola; no se modelan choques ni adelantamientos (#dd(9, 14)).
+ *Sale a la calle.* Se pone en la cola de la puerta a la calle de su escalera y la cruza como cualquier otra puerta.
+ *Abandona el sistema.* Se anota su instante de salida.

== Estructura lógica <sec-estructura>
La figura sigue el recorrido de una _Persona_ por los elementos de @tab-elementos; en las flechas van las probabilidades y las distancias, y las distribuciones y tiempos son los de @sec-dist.

#let nd = (fill: rgb("#e3f1ef"), stroke: 0.8pt + rgb("#2f6f68"))
#let nd2 = (fill: rgb("#fdf3dc"), stroke: 0.8pt + rgb("#9a7416"))
#figure(
  text(size: 8pt, diagram(
    spacing: (6mm, 9mm),
    node-inset: 6pt,
    edge-stroke: 0.7pt,
    node((1, 0), align(center)[*Alarma* ($t = 0$) \ $N_f dot N_p$ personas, \ habitación uniforme entre las $N_h$], name: <al>, shape: fletcher.shapes.pill, ..nd2),
    node((1, 1), align(center)[*Reacción* (sin cola) \ $R_i tilde "Gamma"(k = "2,3"; theta = "43,9")$ s \ media 101 s], name: <re>, ..nd),
    node((1, 2), align(center)[*Salida*], name: <el>, shape: fletcher.shapes.diamond, ..nd),
    node((0, 3), align(center)[*Planta, ruta a la principal* \ por cada sala de la ruta: \ tramo $d / v(D)$ sin canal, \ cola común y puerta $s$], name: <pp>, ..nd),
    node((2, 3), align(center)[*Planta, ruta a la emergencia* \ por cada sala de la ruta: \ tramo $d / v(D)$ sin canal, \ cola común y puerta $s$], name: <pe>, ..nd),
    node((0, 4), align(center)[*Escalera principal* (sin cola) \ tiempo $f dot ell \/ v$ \ $v tilde N("0,51"; "0,18")$ en $["0,07"; "1,7"]$ m/s], name: <ep>, ..nd),
    node((2, 4), align(center)[*Escalera de emergencia* (sin cola) \ tiempo $f dot ell \/ v$ \ $v tilde N("0,51"; "0,18")$ en $["0,07"; "1,7"]$ m/s], name: <ee>, ..nd),
    node((0, 5), align(center)[*Puerta principal* \ 1 canal, cola FIFO \ $s = 1 \/ ("1,03" W)$], name: <dp>, ..nd),
    node((2, 5), align(center)[*Puerta de emergencia* \ 1 canal, cola FIFO \ $s = 1 \/ ("1,03" W)$], name: <de>, ..nd),
    node((1, 6), align(center)[*Exterior* \ registra $t_"sal,i"$, $T_95$ y $T_100$], name: <ex>, shape: fletcher.shapes.pill, ..nd2),
    edge(<al>, <re>, "->"),
    edge(<re>, <el>, "->"),
    edge(<el>, <pp>, "->", [$p_"princ"(rho)$]),
    edge(<el>, <pe>, "->", [$1 - p_"princ"(rho)$]),
    edge(<pp>, <ep>, "->", [$d_P$ hasta el rellano]),
    edge(<pe>, <ee>, "->", [$d_E$ hasta el rellano]),
    edge(<ep>, <dp>, "->", [$f$ plantas · $ell$ por planta]),
    edge(<ee>, <de>, "->", [$f$ plantas · $ell$ por planta]),
    edge(<dp>, <ex>, "->"),
    edge(<de>, <ex>, "->"),
  )),
  caption: [Estructura lógica del modelo. En amarillo, entrada y salida del sistema; en verde, los elementos del modelo.],
) <fig-modelo>

=== Sucesos <sec-sucesos>
Hay nueve tipos de sucesos. Los planificados ocurren en un instante calculado de antemano; los condicionales dependen del estado del sistema. Una persona cuenta para la densidad del nodo en que está, también mientras anda, espera o cruza una puerta.

#figure(
  text(size: 9pt, table(
    columns: (1.1fr, 0.9fr, 1.5fr, 3fr),
    inset: 4pt,
    align: left + top,
    table.header([*Suceso*], [*Tipo*], [*Condición de activación*], [*Acciones (datos que lee y escribe)*]),
    [Inicio de la simulación], [Planificado], [Reloj $= 0$.],
    [Crea las personas en sus habitaciones y sortea su retardo. Para cada una calcula $d_P$ y $d_E$, sortea la salida, y escribe su ruta y su $t_"esc,i"$. Crea un servidor por sala y uno por puerta a la calle. Programa un Fin de reacción por persona. Pone a cero contadores, deja las colas vacías y los canales libres.],
    [Fin de reacción], [Planificado], [Reloj $= R_i$.],
    [Lee la densidad de su habitación y programa el Fin de tramo hasta su primera conexión.],
    [Fin de tramo], [Planificado], [Fin de un tramo recto: ante una puerta, un paso o el centro del rellano.],
    [Ante una puerta, entra al final de la cola común de la sala y se comprueba el Inicio de servicio. Ante un paso, programa la Llegada a nodo tras su largo extra. En el centro del rellano, deja el nodo y programa la Llegada a la puerta de la calle en reloj $+ t_"esc,i"$.],
    [Llegada a nodo], [Planificado], [Llega al punto de entrada del siguiente nodo de su ruta.],
    [Actualiza las personas del nodo que deja y del que ocupa, lee la densidad y programa el Fin de tramo hasta la siguiente conexión o el centro del rellano.],
    [Inicio de servicio], [Condicional], [En la cola común de una sala hay alguien cuya puerta está libre. Se comprueba cuando alguien entra en la cola y cuando queda libre un canal.],
    [Recorre la cola en orden y atiende a cada persona cuya puerta esté libre: la saca de la cola, anota su espera, ocupa el canal y programa el Fin de servicio en reloj $+ s$.],
    [Fin de servicio], [Planificado], [Reloj $=$ inicio del servicio $+ s$.],
    [Libera el canal y suma la persona y el tiempo ocupado a la puerta. Si es interior, provoca la Llegada a nodo al otro lado y comprueba el Inicio de servicio en las dos salas que une (primero la que deja). Si es de la calle, anota $t_"sal,i"$, suma un evacuado y comprueba su cola.],
    [Llegada a la puerta de la calle], [Planificado], [Fin de la bajada por la escalera.],
    [Anota $t_"ll,i"$, entra al final de la cola de la puerta a la calle y se comprueba el Inicio de servicio.],
    [Marca de $T_95$], [Condicional], [Evacuados $= ceil("0,95" dot N)$.],
    [Guarda $T_95$. La réplica sigue.],
    [Fin de la simulación], [Condicional], [Evacuados $= N$.],
    [Guarda $T_100$ y las estadísticas de la réplica, y la detiene.],
  )),
  kind: table,
  caption: [Sucesos del modelo, con su condición de activación y las acciones que ejecutan.],
) <tab-sucesos>

=== Flujo de datos
La figura muestra cómo se mueven los datos entre las rutinas del modelo (esquema de dos fases con avance por sucesos, como en los apuntes de la asignatura).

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
- *Condiciones iniciales*: reloj a 0, todas las personas en sus habitaciones sin haber reaccionado, colas vacías, puertas libres y contadores a 0.
- *Condición de finalización*: han salido todas las personas ($T_100$). Al salir el 95 % se anota $T_95$ y la réplica continúa.
- *Réplicas*: cada una con su propia semilla; los resultados se promedian entre réplicas. Se harán 40 por configuración: en el edificio de ejemplo, con 10 réplicas el intervalo de confianza del 95 % de $T_95$ es de $plus.minus 11$ s, y con unas 40 baja a $plus.minus 5$ s.

== Experimentos <sec-experimentos>
Cada experimento contesta la pregunta principal desde un lado distinto. Si un resultado no cuadra con la realidad, el tipo de dato que falla indica qué pieza del ensamblaje revisar: el reparto entre salidas apunta a la elección de salida, los primeros en salir al retardo y la duración total al movimiento.

*E1. Edificio bajo frente a un simulacro.* El Bloco A de Gasparetto et al. (2018), un edificio docente de 4 plantas con 2 escaleras protegidas y 2 salidas, igual que nuestro esquema. Se conocen el plano, las personas por planta (78, 151, 87 y 13; 329 en total), los anchos (puertas de escalera de 1,40 m; salidas de 2,00 y 1,65 m) y los 11,20 m de altura desde la planta de salida hasta la última ($h_p approx "3,73"$ m). En el simulacro el desalojo duró 173 s, los primeros salieron a los 19 y 33 s por cada salida, los últimos a los 173 y 127 s, y el reparto fue del 78,1 % y 21,9 %; con Pathfinder obtuvieron 146,2 s y un 59,9 % y 40,1 %. Se comparan esos datos (no publican $T_95$) en dos escenarios de retardo: el del modelo (media 101 s) y uno de 30 s, porque el simulacro fue con aviso y los autores estiman unos 29,5 s antes de moverse. Para hacerlo hay que digitalizar el plano tomando como escala los 1.133 m² de cada planta alta y permitir una población distinta en cada planta.

*E2. Edificio alto frente a los simulacros del NIST.* Los edificios 4, 5 y 8 del NIST, que tienen dos escaleras. Su $T_95$ medido por escalera fue de 564 y 631 s (4A y 4B), 601 y 587 s (5A y 5B) y 1043 y 922 s (8N y 8S)#nist[tabla 19, p. 115], y la geometría de cada escalera está en su apéndice A. El simulador del propio NIST quedó dentro de un ±17 %, y ese es el listón. Como la $k$ del retardo sale de estos mismos edificios, se repite cada uno con la media de retardo de su escalera (tabla 18 del NIST).

*E3. Todos por la salida principal.* Sobre el edificio de E1, $p_"princ" = 1$ frente a la logística. Si el modelo es coherente con Sagun, $T_95$ debería subir en torno a un 20 % sin añadir ninguna penalización (#D(11)).

*E4. Sensibilidad.* Cuánto cambia $T_95$ con las piezas más inciertas: la media del retardo (101 y 141 s) y su $k$, el perfil de escalera (español y estadounidense) y $h_p$, el ancho de las puertas (0,8 y 1,2 m) y el flujo alternativo de las puertas (0,93 s de cruce).


== Decisiones de modelado
En esta parte se justifica *por qué* el modelo es como es. Cada decisión tiene un identificador (D1, D2…) al que se refiere la Parte I, y un tipo que dice de dónde viene.

=== Criterio y tipos de decisión <sec-criterio>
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

=== Registro de decisiones <sec-decisiones>
Los valores y fórmulas de cada decisión están en @tab-dist y @tab-funciones; aquí solo se dice de dónde salen y por qué. Las decisiones de tipo E se cuentan con detalle en la Parte III, y los límites de todas se resumen en @sec-limitaciones.

#[
  #show figure: set block(breakable: true)
  #figure(
    text(size: 9pt, table(
      columns: (auto, 2.4fr, auto, 1.5fr, 3fr),
      inset: 4pt,
      align: left + top,
      table.header([*ID*], [*Decisión*], [*Tipo*], [*Fuente*], [*Por qué*]),

      table.cell(colspan: 5, fill: luma(235))[*Edificio y estructura*],
      [#dec(1)], [*Datos del edificio.* $N_f$ plantas iguales con $N_p$ personas, puertas de 0,8 m por defecto y escalera dada por el usuario o, si falta, con el perfil español.],
      [T / H], [VTT#vtt[sec. 4.5, p. 25]; NIST#nist[sec. 3.3, ec. 4, p. 45]; CTE DB-SUA; RD 486/1997],
      [0,8 m está dentro de lo medido (0,7 a 2,0 m). $ell$ se calcula como el NIST mide sus velocidades: peldaños en diagonal más un arco en cada rellano (9 a 10,5 m por planta). El perfil por defecto toma los límites de la norma (huella mínima, contrahuella máxima y ancho mínimo); la altura de 3,5 m y los dos tramos por planta son nuestros.],

      [#dec(2)], [*Planta como grafo.* Salas rectangulares unidas por puertas o pasos en el centro de la pared común; dentro de cada sala se anda en línea recta.],
      [H], [NIST#nist[p. 118, figura 31]],
      [No hay planos públicos con resultados de evacuación y el propio NIST valida sin geometría interior. Es lo mínimo que permite calcular caminos y densidad por zona.],

      [#dec(3)], [*Reparto inicial.* Uniforme entre las habitaciones de la planta.],
      [H], [Tema 3, diap. 20],
      [El NIST reparte por plantas, no dentro de ellas.],

      table.cell(colspan: 5, fill: luma(235))[*Persona antes de moverse*],
      [#dec(4)], [*Acciones previas.* No se modelan aparte: van dentro del retardo.],
      [E], [Averill#averill[diap. 25]; NIST#nist[sec. 2.1 y tabla 1, pp. 10-12]],
      [Los retardos medidos en simulacros con alarma ya las incluyen (en Purser y Raggio la gente recogió sus cosas y la media fue de 46 s); sumarlas las contaría dos veces.],

      [#dec(5)], [*Retardo de reacción.* Gamma de media 101 s y $k = "2,3"$.],
      [T], [Gwynne (2007) vía NIST#nist[sec. 2.1 y tabla 1, pp. 10-12]; NIST#nist[tabla 18, p. 114]],
      [La media es la de una oficina de 4 plantas con alarma (348 personas), la más parecida a un edificio de oficinas genérico. $k$ sale de ajustar por momentos los Weibull de las escaleras del NIST (edificios 4 a 8). Un valor fijo ignoraría la variabilidad.],

      [#dec(6)], [*Coste por acción previa.* Descartado.],
      [E], [Galea#galea[tabla V, p. 513]],
      [Sale del 11-S, medido desde el impacto, con muestras de 11, 6 y 2 personas, y el retardo de #D(5) ya incluye las acciones.],

      table.cell(colspan: 5, fill: luma(235))[*Movimiento*],
      [#dec(7)], [*Camino por la planta.* El más corto hasta el centro del rellano de la salida elegida.],
      [H], [Sagun#sagun[sec. 4.2, pp. 454-455]],
      [Es la opción más simple; en Sagun la multitud, las señales y los obstáculos no resultaron significativos.],

      [#dec(8)], [*Velocidad en planta.* Según la densidad del nodo, con un mínimo de 0,1 m/s.],
      [T], [NIST#nist[ec. 1, p. 34 y ec. 25, p. 111] (SFPE)],
      [Es la relación del SFPE para pasillos y puertas ($k_t = 84$ m/min = 1,4 m/s), continua en 0,54 pers/m². El mínimo es nuestro: sin él la persona se pararía a partir de 3,76 pers/m².],

      [#dec(9)], [*Escalera.* Sin cola; velocidad Normal truncada ajustada a la media armónica del NIST.],
      [T / H], [NIST#nist[tabla 5, p. 63; sec. 4.1.4 y apéndice B]],
      [La velocidad medida ya incluye el atasco medio en la escalera. El NIST da 0,44 ± 0,19 m/s como media armónica; como el tiempo es $f ell / v$, se ajustan $mu$ y $sigma$ por momentos para reproducir esa media y esa desviación.],

      table.cell(colspan: 5, fill: luma(235))[*Elección de salida*],
      [#dec(10)], [*Elección de salida.* Bernoulli con una logística en $rho = d_E / d_P$.],
      [H], [Sagun#sagun[tabla 1, p. 455]],
      [La preferencia depende de la distancia relativa. Ajuste a los tres puntos de Sagun (39, 74 y 95 % para $rho = 1/2$, 1 y 2); *la deducción la generó una IA* (@sec-logistica).],

      [#dec(11)], [*Sin penalización del 20 % en la principal.*],
      [E], [Sagun#sagun[sec. 4.3 y tabla 4]],
      [El +20 % sale de un reparto desequilibrado, no de un retardo de la puerta; debería salir solo de la distancia y las colas (se comprueba en E3).],

      table.cell(colspan: 5, fill: luma(235))[*Puertas*],
      [#dec(12)], [*Sala como servidor; puertas como canales.* Cola común por sala; el servicio es cruzar la puerta, $s = 1 / ("1,03" W)$; el recorrido hasta ella no ocupa canal.],
      [T / H], [VTT#vtt[sec. 4.5, p. 28]],
      [1,03 personas/s por metro es la mediana medida (alternativa lineal: 0,93 s#vtt[figura 11, p. 26]). La cola común es nuestra: con rutas fijas atiende en el mismo orden que una cola por puerta, pero mide las esperas por sala. No hay medidas de colas en puertas interiores: Sagun solo recoge atascos en la escalera de la principal#sagun[sec. 4.1.7, p. 453] y el NIST no vio colas en las puertas de salida#nist[p. 125].],

      table.cell(colspan: 5, fill: luma(235))[*Observado en los estudios y no modelado, o sustituido*],
      [#dec(13)], [*Comportamiento en grupo.* No se modela; solo su efecto en el retardo.],
      [O], [NIST#nist[sec. 5.4.2]; Averill#averill[diap. 25]],
      [Se observa, pero no hay datos para modelarlo persona a persona.],

      [#dec(14)], [*Choques y adelantamientos.* No se modelan.],
      [O], [NIST#nist[sec. 2.2.5 y 6.5]],
      [El NIST tampoco los tuvo en cuenta.],

      [#dec(15)], [*Individualidad* (edad, peso, cansancio…). No se modela.],
      [O], [NIST#nist[Resumen ejecutivo]],
      [No es imprescindible para el tiempo final.],

      [#dec(16)], [*Forma de la escalera.* Solo sirve para calcular $ell$ (#D(1)).],
      [O], [NIST#nist[Resumen ejecutivo y sec. 6.4]],
      [El NIST no vio efecto significativo del ancho ni del escalón sobre la velocidad.],

      [#dec(17)], [*Rachas de salida (Hawkes).* Sustituidas por #D(12).],
      [E], [NIST#nist[tabla 13, p. 90; sec. 5.7, nota 27]],
      [Sus parámetros son de tiempos de escalera, no de puertas, y la velocidad ya depende de la densidad: penalizaría dos veces.],

      [#dec(18)], [*Weibull del NIST para el retardo.* Sustituida por la Gamma de #D(5).],
      [E], [NIST#nist[tabla 18, p. 114]],
      [Incluye la caminata; la Gamma modela el tiempo de una tarea (Tema 3, diap. 17).],
    )),
    caption: [Registro de decisiones de modelado.],
    kind: table,
  ) <tab-decisiones>
]

=== Derivación de la elección de salida <sec-logistica>
La tabla 1 de Sagun solo da tres puntos: la probabilidad de elegir la principal es del 39, 74 y 95 % para $rho = 1/2$, $1$ y $2$. La idea inicial era interpolar entre ellos, pero eso no dice qué pasa fuera de ese rango de $rho$. Una logística sí: da siempre una probabilidad entre 0 y 1, tiende a 0 cuando $rho -> 0$ (la emergencia está mucho más cerca) y a 1 cuando $rho -> infinity$.

Se plantea $"logit"(p) = ln(p / (1 - p)) = a + b ln rho$ y se ajusta por mínimos cuadrados a los tres puntos:

#figure(
  table(
    columns: 4,
    inset: 5pt,
    align: center + horizon,
    table.header([*$rho$*], [*$ln rho$*], [*$p$ (Sagun)*], [*$"logit"(p)$*]),
    [$1/2$], [$-"0,693"$], [$"0,39"$], [$-"0,447"$],
    [$1$], [$0$], [$"0,74"$], [$"1,046"$],
    [$2$], [$"0,693"$], [$"0,95"$], [$"2,944"$],
  ),
  caption: [Puntos de Sagun en escala logit.],
) <tab-logit>

Como los $ln rho$ son simétricos respecto a 0, la pendiente es $b = (y_3 - y_1) / (2 ln 2) approx "2,45"$ y la ordenada es la media de los $"logit"$, $a approx "1,18"$. La fórmula equivale a $"odds" = e^a rho^b approx "3,26" dot rho^("2,45")$: las probabilidades de elegir la principal frente a la emergencia crecen como una potencia de $rho$. Reproduce 37, 77 y 95 %. Esta deducción la generó una IA, como solución a los problemas de la interpolación en los extremos.

=== Limitaciones <sec-limitaciones>
- No se modela el comportamiento en grupo ni los choques y adelantamientos: los estudios lo observan, pero no hay datos para hacerlo a nivel de individuo (#dd(13, 14)).
- La dispersión del retardo (Gamma con $k = "2,3"$) es una cota alta: el tiempo del NIST incluye la caminata y viene de simulacros. El ajuste es por momentos, sin contraste de bondad (con media 101 s, los extremos esperables en 348 personas serían de unos 5 a 380 s, frente a los 19 a 269 s observados), y la media sale de un único edificio (#dd(5)).
- La fórmula logística de elección de salida es una deducción generada por IA a partir de tres puntos, y se apoya en oficinas de una o dos plantas; fuera de $rho in [1/2, 2]$ es extrapolación. El camino más corto (#D(7)) también viene de oficinas pequeñas con ocupantes que conocían el edificio (#dd(7, 10)).
- Si el usuario no da la escalera, se usa el perfil español por defecto: peldaños en el límite de la norma, dos tramos por planta y 3,5 m entre plantas. El perfil mueve $ell$ un ±5 %; la altura entre plantas, bastante más. Las velocidades del NIST se midieron en escaleras de 15 a 20 cm de contrahuella#nist[tabla 4, pp. 47-48]: fuera de ese rango son extrapolación (#dd(1, 9)).
- La velocidad en escalera se ajusta por momentos a la media armónica y la desviación que da el NIST; sin datos individuales no hay contraste de bondad (#dd(9)).
- No se modelan las rachas de salida por la puerta (Hawkes) (#dd(17)).
- La estructura de la planta como grafo es una hipótesis de diseño sin planos reales con resultados con los que contrastarla (#dd(2)).
- Dentro de cada sala se anda en línea recta, sin muebles ni obstáculos, y cada puerta está en el centro de la pared común de sus dos salas (#dd(2, 7)).
- La sala como servidor con cola común es hipótesis nuestra: no hay medidas de colas ante puertas interiores. Cada puerta deja pasar como mucho $"1,03" dot W$ personas/s, la mediana medida, sea cual sea la situación (#dd(12)).

= Parte II: Implementación
Esta parte describe *cómo* está programado el modelo de la Parte I. Cada decisión del registro (Parte II) aparece aquí en el punto del código donde se aplica, con su referencia «D1», «D2»….

== Diseño
El programa se divide en tres capas con una dependencia en un solo sentido: la *interfaz* solo lee lo que produce la *simulación*, y esta solo usa el *modelo*. El modelo no sabe que existe una ventana, así que se puede ejecutar sin interfaz (`--sin-interfaz`) y obtener exactamente los mismos tiempos.

#figure(
  table(
    columns: (auto, 2fr, 2fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Capa*], [*Módulos*], [*Responsabilidad*]),
    [Modelo], [`config`, `entitys`, `resources` y `system` (en `model`)], [Lee y valida el edificio, define la persona, las salas como servidores con cola común, las puertas (canales) y la lista de sucesos, y ejecuta una réplica (`Building`).],
    [Simulación y resultados], [`simulation`, `result`], [Avanza un `Building` y guarda una instantánea por segundo para la animación; calcula las métricas de una réplica y las escribe en el CSV.],
    [Interfaz], [`interface` y sus submódulos `building3d`, `floor_graph`, `camera`, `hover` y `settings`], [Reproduce las instantáneas con macroquad: vista 3D del edificio, plano de cada planta, cámara, tarjetas de información al pasar el ratón y menú de ajustes de los parámetros.],
  ),
  caption: [Capas del programa y módulos de cada una.],
) <tab-capas>

=== Clases <sec-clases>
Los diagramas se generan con el paquete _sourcecraft_ a partir del código fuente. Como el paquete no admite ficheros grandes (Typst limita las iteraciones de un bucle), se dibujan a partir de un esqueleto de cada `.rs`, sin comentarios, pruebas ni cuerpos de función, extraído con un script auxiliar. Las flechas las infiere el paquete según la propiedad del campo: *composición* si la estructura posee el valor (`T`, `Vec<T>`, `Option<T>`), *agregación* si lo toma prestado (`&T`) y *dependencia* si solo aparece en parámetros de métodos. El crate no define traits propios: solo implementa los de la librería estándar (`Ord`, `PartialOrd`, `PartialEq`, `Eq` para el elemento de la lista de sucesos) y deriva `Deserialize`, `Clone` o `Debug`, así que no hay relaciones de herencia ni de implementación que dibujar.

==== Modelo
La clase central es `Building`: posee el plano (`FloorPlan`), las personas, las puertas, los servidores (uno por sala y uno por puerta a la calle) y la lista de sucesos, y es la única que modifica el estado.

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
    [`FloorPlan`], [`config.rs`], [Edificio ya validado: plantas, personas de cada planta (`people_per_floor`, y `population()` para $N$), semilla, réplicas (40 por defecto), parámetros —con el perfil efectivo de la escalera en `params.escalera`—, nodos y conexiones de la planta tipo y los rellanos de las dos escaleras. `stair_length_per_floor()` da $ell$.],
    [`Population`], [`config.rs`], [`personas_por_planta`: un entero (`Uniform`, la misma cifra en cada planta) o una lista (`PerFloor`, una cifra por planta; debe tener tantos valores como plantas). `per_floor` la expande (#D(1)).],
    [`Pais`, `StairProfile`, `StairSection`], [`config.rs`], [Perfil de la escalera (#D(1)). `Pais` es el país cuyo estándar se usa por defecto: hoy solo existe `Espana`; para añadir otro basta una variante y su rama en `Pais::standard`, y `ALL` lo ofrece al menú de ajustes. `StairProfile` guarda $c$, $H$, $w$ y $h_p$ (`contrahuella`, `huella`, `ancho`, `altura_planta`) y calcula $n$ (`steps`) y $ell$ (`length_per_floor`). `StairSection` es la sección opcional `[escalera]` del TOML, cuyos valores sustituyen a los del país (`profile`).],
    [`Parameters`], [`config.rs`], [Los 19 parámetros editables de `[parametros]` con sus valores por defecto (retardo, logística, velocidad en planta, velocidad en escalera, flujo y anchos de puerta, y los opcionales `probabilidad_principal` y `tiempo_cruce`, `None` por defecto), más el perfil de la escalera (`escalera`, que no viene de `[parametros]` sino de `[escalera]`). El menú de ajustes edita esos 19 más las 4 medidas del perfil: 23 campos.],
    [`NodeTemplate`, `ConnectionTemplate`], [`config.rs`], [Habitación o pasillo (un rectángulo, de donde salen su área $A$ y su centro) y conexión (puerta de ancho $W$ o paso con largo extra opcional) del grafo de la planta (#D(2)).],
    [`Person`], [`entitys.rs`], [La única entidad (@sec-modelo): planta, habitación inicial, retardo $R_i$, $d_P$, $d_E$, $p_"princ"$, salida, ruta, tiempo de escalera e instantes de llegada y salida.],
    [`Location`], [`entitys.rs`], [Dónde está la persona: reaccionando, en la cola común de su sala o de la calle (`InQueue`), en servicio en un canal (`InService`: cruza la puerta), andando sin canal (hacia una puerta, un paso o el centro del rellano), en escalera o fuera. Las variantes con inicio y fin guardan sus puntos para que la interfaz interpole su posición (`point_at`).],
    [`Server`], [`resources.rs`], [Servidor de una sala o de una puerta a la calle: cola común FIFO (`VecDeque`), sus canales (las puertas que la tocan) y los acumuladores de la cola (`QueueStats`: atendidos, esperas, cola máxima) (#D(12)).],
    [`Door`], [`resources.rs`], [Canal de capacidad 1: ancho $W$, tiempo de cruce $s = 1/("1,03" dot W)$ (o el `tiempo_cruce` fijo, si se da), quién lo ocupa (un solo indicador para los dos sentidos) y sus acumuladores (`DoorStats`: atendidos, tiempo ocupada, flujo medio). Puede ser interior o de la calle.],
    [`Event`, `EventQueue`], [`resources.rs`], [Los cinco sucesos que viven en la lista (`ReactionEnd`, `LegEnd`, `NodeArrival`, `ServiceEnd` y `StreetArrival`) y la lista de sucesos (`BinaryHeap` ordenado por instante y, a igual instante, por orden de programación). Los demás sucesos de la Parte I no están en la lista; ver @tab-sucesos-codigo.],
    [`Building`], [`system.rs`], [Una réplica: posee plano, personas, puertas, servidores, ocupación de cada nodo, lista de sucesos, reloj, evacuados, $T_95$ y $T_100$.],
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
).join("\n\n")
#let src-ajustes = read("uml/settings.rs")
#let src-vistas = (
  read("uml/camera.rs"),
  read("uml/building3d.rs"),
  read("uml/floor_graph.rs"),
).join("\n\n")

#figure(
  source-diagram(src-interfaz, grammar: "rust", max-height: 14cm),
  caption: [Diagrama de clases del bucle de la interfaz y las tarjetas (`interface.rs`, `hover.rs`).],
) <fig-clases-interfaz>

#figure(
  source-diagram(src-ajustes, grammar: "rust", max-height: 10cm),
  caption: [Diagrama de clases del menú de ajustes (`settings.rs`).],
) <fig-clases-ajustes>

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
    [`code/`], [Crate de Rust con el simulador (`Cargo.toml`, `src/`) y el edificio de ejemplo `edificio.toml`.],
    [`docs/`], [Esta documentación en PDF (`main.pdf`).],
    [`experiments/`], [Planos, scripts (`run.sh`, `summarize.py`), salidas y resúmenes de los experimentos E1 a E4.],
    [`README.md`], [Instrucciones de descarga y ejecución del binario.],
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
    [`main.rs`], [Punto de entrada: lee argumentos, carga el plano, lanza las réplicas, imprime el resumen (plantas, $N$ y personas por planta, réplicas y semilla), escribe el CSV y abre la ventana.],
    [`model/mod.rs`], [Declara los submódulos del modelo.],
    [`model/config.rs`], [Lectura y validación de `edificio.toml`, población por planta, perfil de escalera por país, parámetros por defecto, Dijkstra y rutas.],
    [`model/entitys.rs`], [`Person`, `Location` (con `point_at` para interpolar), `ExitKind`, `Decision`, `QueueWait`.],
    [`model/resources.rs`], [`Server` (sala o calle con cola común y canales), `Door` (canal), sus estadísticas, `Event` y `EventQueue`.],
    [`model/system.rs`], [`Building`: inicio de la réplica, bucle de sucesos y muestreo de las distribuciones.],
    [`simulation.rs`], [`Simulation` (con instantáneas por segundo) y `run_headless`.],
    [`result.rs`], [`SimulationResult` y escritura del CSV (incluidas la primera y la última salida y el $T_95$ de cada puerta a la calle).],
    [`interface.rs`], [Bucle de macroquad, controles de reproducción, vistas, línea de tiempo y panel de resultados.],
    [`interface/building3d.rs`], [Vista 3D ortográfica del edificio con escaleras y puertas de la calle; las losas se separan la altura entre plantas $h_p$ (no el recorrido $ell$).],
    [`interface/floor_graph.rs`], [Plano de una planta: paredes, puertas (en blanco si su canal está ocupado), la cola común dentro de cada sala, quien anda hacia su puerta o la está cruzando, y las colas de la calle.],
    [`interface/camera.rs`], [Posición de cámara, animación entre vistas, proyección y selección de planta.],
    [`interface/hover.rs`], [Qué hay bajo el puntero y las tarjetas de información con el cálculo paso a paso.],
    [`interface/settings.rs`], [Menú de ajustes: edita los 23 campos (los 19 parámetros de `Parameters`, con `probabilidad_principal` y `tiempo_cruce` opcionales, y las 4 medidas del perfil de escalera, más el país), agrupados por decisión, los valida con las mismas reglas que el TOML y vuelve a simular la réplica mostrada con la misma planta y semilla. No escribe ningún archivo.],
  ),
  caption: [Contenido de cada archivo del código.],
)

== Dónde se aplica la Parte I <sec-correspondencia>
La @tab-correspondencia dice, para cada elemento y decisión de la Parte I, en qué punto del código se aplica.

#figure(
  text(size: 9pt, table(
    columns: (auto, 1.2fr, 2fr),
    inset: 4pt,
    align: left + top,
    table.header([*Decisión / elemento*], [*Dónde*], [*Cómo*]),
    [#D(1) Datos del edificio y escalera], [`config.rs`: `Population`, `Pais`, `StairProfile`, `StairSection`; `system.rs`: `stair_time`], [Población por planta, anchos de puerta, perfil de país con sustituciones y $ell = n sqrt((h_p / n)^2 + H^2) + pi w$; $t_"esc" = f dot ell / v$.],
    [#D(2) Planta como grafo], [`config.rs`: `NodeTemplate`, `ConnectionTemplate`], [Nodos rectangulares y conexiones en el centro de la pared común.],
    [#D(3) Reparto inicial], [`Building::new`], [Habitación uniforme entre las de la planta.],
    [#D(4), #D(5), #D(6) Retardo], [`reaction_distribution`], [Gamma de media `retardo_media` (101 s) y `retardo_k` (2,3).],
    [#D(7) Camino más corto], [`config.rs`: Dijkstra, `route`], [Sobre los puntos de conexión; fija $d_P$, $d_E$ y la ruta.],
    [#D(8) Velocidad en planta], [`walking_speed`], [Recta continua en 0,54 pers/m² con mínimo 0,1 m/s.],
    [#D(9) Escalera], [`sample_stair_speed`], [Normal truncada por rechazo (`escalera_media` 0,51; `escalera_desviacion` 0,18; en $[0,07; 1,7]$), sin cola.],
    [#D(10), #D(11) Elección de salida], [`main_exit_probability`], [Logística de $rho$; con `probabilidad_principal` (E3), constante. Sin penalización del 20 %.],
    [#D(12) Sala servidor, puertas canales], [`resources.rs`: `Server`, `Door`; `dispatch`, `start_service`], [Cola común por sala; servicio $s = 1 / ("1,03" dot W)$ o `tiempo_cruce` (E4); andar hasta la puerta no ocupa canal.],
    [#D(13), #D(14), #D(15), #D(16), #D(17), #D(18)], [—], [Omitidas o sustituidas: no tienen código.],
    [Experimentos E1–E4], [`edificio.toml` y opciones], [E1: población por planta y $h_p$; E3: `probabilidad_principal`; E4: `retardo_media`/`retardo_k`, `[escalera]`, anchos y `tiempo_cruce`.],
  )),
  kind: table,
  caption: [Aplicación de cada decisión de la Parte I en el código.],
) <tab-correspondencia>

== Explicación del código
=== Lectura y validación del edificio
`FloorPlan::from_config` convierte la configuración leída del TOML en un plano validado. Comprueba, entre otras cosas, que hay al menos una planta y una réplica, que las habitaciones tienen tamaño positivo y nombres únicos, que hay como máximo una habitación de cada tipo de escalera y al menos una, que una puerta no lleva longitud y un paso no lleva ancho, que dos salas conectadas comparten un tramo de pared de largo positivo (su centro es el punto de la conexión, el mismo donde la interfaz dibuja la puerta) y que *toda habitación llega a alguna escalera*. De cada rectángulo salen el área, el centro y el dibujo de la sala. Los parámetros que el usuario no escribe toman los valores por defecto de `Parameters`. Las réplicas valen 40 si no se escriben (`DEFAULT_REPLICAS`, @sec-condiciones).

*Población.* `personas_por_planta` es un entero o una lista con una cifra por planta (`Population`); la lista debe tener tantos valores como plantas, y $N$ es la suma (`FloorPlan::population`). El edificio de E1 se escribe `[78, 151, 87, 13]` ($N = 329$).

*Escalera (#D(1)).* El perfil sale de la sección opcional `[escalera]`, que sustituye al antiguo campo `[edificio] altura`: `pais` (`"España"`, el único y el valor por defecto) da el perfil estándar ($c = "0,175"$ m, $H = "0,28"$ m, $w = 1$ m, $h_p = "3,5"$ m) y `altura_planta`, `contrahuella`, `huella` y `ancho` sustituyen a $h_p$, $c$, $H$ y $w$. Con el perfil resultante (`StairProfile`) se calcula la longitud recorrida por planta $ell = n sqrt((h_p / n)^2 + H^2) + pi w$, con $n = ceil(h_p / c)$ (`steps` y `length_per_floor`): con el perfil español, $n = 20$ y $ell approx "9,75"$ m. Las cuatro medidas deben ser positivas (`validate_params`: «El parámetro huella debe ser positivo»…). Para añadir un país, una variante de `Pais` y una rama en `Pais::standard`.

*Parámetros opcionales (E3, E4).* En `[parametros]`, `probabilidad_principal` fija $p_"princ"$ en $[0, 1]$ en lugar de la logística (#D(10)), y `tiempo_cruce` fija el cruce $s$ de toda puerta en lugar de $1 / ("1,03" dot W)$ (#D(12)); sin ellos, el modelo es el de la Parte I. Sirven para E3 ($p_"princ" = 1$) y para el flujo alternativo de E4 ($s = "0,93"$ s).

*Velocidad en escalera.* Por defecto `escalera_media` $= "0,51"$ y `escalera_desviacion` $= "0,18"$ (media armónica 0,44 m/s, #D(9)).

Dijkstra trabaja sobre los puntos de conexión (el centro del tramo de pared común de dos salas), con rectas dentro de cada sala y 0 m al cruzar una puerta o el largo de un paso; el origen es el centro de la habitación y el destino, el centro del rellano. Así se obtienen $d_P$ y $d_E$ de cada persona (#D(7)).

=== Inicio de la réplica
`Building::new` ejecuta el suceso _Inicio de la simulación_. Crea una puerta interior por cada conexión de tipo puerta de cada planta y una puerta a la calle por escalera; un servidor por sala de cada planta (mismo índice que su nodo global), con las puertas que la tocan como canales, y un servidor de un canal por cada puerta a la calle. Después recorre planta a planta y, en cada una, tantas personas como indique `people_per_floor[planta]`, sorteando *siempre en el mismo orden*: habitación (uniforme), retardo (Gamma), un uniforme para la salida (solo si ambas escaleras son accesibles) y velocidad en escalera (Normal truncada por rechazo). La velocidad en escalera se sortea siempre, aunque la persona esté en la planta baja (allí $t_"esc" = 0$), para que el consumo de números aleatorios no dependa de la planta. La ruta y la salida se fijan aquí y no al acabar el retardo: la geometría no cambia durante la réplica, así que el resultado es estadísticamente equivalente. Con eso fija el tiempo de escalera $t_"esc" = f dot ell / v$ y programa un _Fin de reacción_ por persona. Como los sucesos posteriores no consumen azar, la misma semilla reproduce la misma réplica; la réplica $i$ usa la semilla base más $i$.

La probabilidad de elegir la principal sale de `main_exit_probability` (#D(10)), con cuatro casos límite que se ven en pantalla:

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Caso*], [*$p_"princ"$*], [*Motivo*]),
    [$d_P = 0$ y $d_E = 0$], [$1 \/ (1 + e^(-"1,18"))$], [$rho = 1$ por convenio.],
    [$d_P = 0$], [1], [Ya está en la principal.],
    [$d_E = 0$], [0], [Ya está en la de emergencia: la tarjeta muestra «EMERGENCIA 100 %».],
    [Solo una escalera accesible], [1 ó 0], [No se sortea la salida.],
    [Ninguno de los anteriores], [Logística de $rho = d_E / d_P$], [#D(10).],
    [`probabilidad_principal` fijada], [El valor fijado], [E3: sustituye a todo lo anterior (`main_exit_probability` lo devuelve antes de mirar las distancias). Con 1 o 0 todos van a una salida; la ruta y $p_"princ"$ guardada en la persona son las del valor fijo.],
  ),
  caption: [Cálculo de $p_"princ"$ según las distancias a cada salida.],
)

Un $d_E = 0$ solo puede darse si el centro de la habitación coincide con el del rellano y el trayecto no tiene largo; no significa que la persona esté _dentro_ de la escalera (solo se colocan personas en habitaciones). La tarjeta de la persona 23 que motivó este apartado salió con el modelo anterior, donde la distancia era solo la suma de longitudes de conexión y una habitación unida a la escalera únicamente por puertas (0 m) tenía distancia 0. Tanto $d_P$, $d_E$ y $p_"princ"$ como la salida elegida se fijan en $t = 0$ y siguen en la tarjeta cuando la persona ya ha salido («Planta: fuera»).

=== Sucesos
`Building::handle` despacha cada suceso de la lista. La Parte I define nueve tipos de sucesos (@tab-sucesos) y el código los reparte así: cinco están en la lista de sucesos (`Event`); el *Inicio de la simulación* es `Building::new`; el *Inicio de servicio*, condicional, lo comprueba `dispatch` cada vez que alguien entra en una cola o queda libre un canal; y la *Marca de $T_95$* y el *Fin de la simulación* son condiciones que `service_end` comprueba al evacuar a cada persona (evacuados $= ceil("0,95" dot N)$, con `t95_rank`, y evacuados $= N$), sin entrada propia en la lista.

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 5pt,
    align: left + horizon,
    table.header([*Suceso del modelo*], [*Código*], [*Qué hace en el código*]),
    [Inicio de la simulación], [`Building::new`], [Crea personas, puertas y servidores y programa un `ReactionEnd` por persona (ver «Inicio de la réplica»).],
    [Fin de reacción], [`ReactionEnd` $->$ `ready`], [La persona sale desde el centro de su habitación y anda sin canal hasta su primera conexión.],
    [Fin de tramo], [`LegEnd` $->$ `leg_end`], [Fin de un tramo sin canal: ante una puerta entra en la cola común (`join_queue`); ante un paso, lo cruza en $"largo" / v(D)$ y programa `NodeArrival`; en el centro del rellano empieza a bajar.],
    [Llegada a nodo], [`NodeArrival` $->$ `ready`], [Actualiza la ocupación del nodo que deja y del que ocupa y pone a la persona a andar desde el punto de entrada hasta su siguiente conexión o el centro del rellano.],
    [Inicio de servicio], [`dispatch` $->$ `start_service`], [Recorre la cola común en orden y atiende a cada persona cuya puerta de ruta esté libre (`route_door`); ocupa el canal $s$ ($= 1 / ("1,03" dot W)$ o `tiempo_cruce`; andar hasta la puerta no ocupa el canal) y programa `ServiceEnd`.],
    [Fin de servicio], [`ServiceEnd` $->$ `service_end`], [Libera el canal. Si es interior, programa la llegada al nodo del otro lado y llama a `dispatch` en la sala que dejó y en la del otro lado; si es de la calle, anota $t_"sal"$, suma un evacuado, marca $T_95$ y $T_100$ y atiende la cola de la calle.],
    [Marca de $T_95$ y Fin de la simulación], [`service_end` (puerta a la calle)], [Condiciones, no entradas de la lista: al evacuar a la persona número $ceil("0,95" dot N)$ guarda $T_95$ y al evacuar a la $N$-ésima guarda $T_100$; la réplica acaba al vaciarse la lista.],
    [Llegada a la puerta de la calle], [`StreetArrival`], [Anota $t_"ll"$ (y la llegada a la escalera si no está en planta baja) y pone a la persona en la cola común de la calle (`join_queue`).],
  ),
  caption: [Sucesos del modelo y las funciones que los implementan.],
) <tab-sucesos-codigo>

Cada persona, al llegar a una sala (o al acabar su retardo), pasa por `ready`: anda en línea recta, sin canal, hasta su siguiente conexión a $v(D)$, con la densidad de ese nodo al empezar el tramo (#D(8)). Al acabar el tramo (`leg_end`), si es una puerta, `join_queue` la pone al final de la cola común (`Location::InQueue`, junto a la puerta) y llama a `dispatch`; si es un paso, cruza el largo. Si ya no le quedan conexiones está en el rellano de su escalera: anda sin canal hasta el centro y, en `leg_end`, se programa un `StreetArrival` en el reloj más $t_"esc"$ (#D(9)).

`dispatch` recorre la cola del servidor en orden: para cada persona busca su puerta de ruta (`route_door`) y, si está libre, la saca de la cola y llama a `start_service`; si está ocupada pasa a la siguiente sin cambiar su puesto. Así nunca hay más de $c$ personas en servicio en una sala, y tras cada llamada nadie espera con su puerta libre. `start_service` anota la espera (el instante de inicio menos el de entrada en la cola) en la persona y en los acumuladores del servidor, ocupa el canal y deja a la persona en `Location::InService` hasta reloj $+ s$ (#D(12)). `service_end` libera el canal, suma la persona y el tiempo ocupado a la puerta y vuelve a llamar a `dispatch` en las dos salas que une (primero la que se deja), porque la puerta es canal de las dos según el sentido.

$T_95$ y $T_100$ no detienen la réplica: se anotan cuando el número de evacuados llega a $ceil("0,95" dot N)$ y a $N$ (siempre con la población total, aunque cada planta tenga una cifra distinta), y el bucle termina al vaciarse la lista de sucesos.

=== Simulación, resultados e interfaz
`Simulation::step` avanza el reloj un segundo con `advance_to` y guarda una instantánea (estado de cada persona, atendidos por puerta y la cola común de cada servidor en orden) hasta que la réplica termina. `run_headless` hace lo mismo sin instantáneas; una prueba comprueba que ambas dan los mismos tiempos de salida.

`SimulationResult::from_building` calcula, por réplica, $T_95$, $T_100$, los tiempos medios de evacuación, reacción y espera, y por cada puerta de la calle los evacuados, su porcentaje, la espera media y máxima en su cola, la cola máxima, el flujo medio, el instante de su primera y de su última salida y su $T_95$ propio (persona $ceil("0,95" n)$ de las $n$ que salieron por ella; vacío si nadie), además de los datos de cada escalera. Para cada sala con puertas (`RoomResult`, nombrada «P\<planta\> \<sala\>») da los atendidos, la cola común máxima y la espera media y máxima; para cada puerta interior (`DoorResult`), las personas que la cruzaron, el tiempo ocupada y el flujo medio. Se escriben en `resultados.csv` con columnas `replica,metrica,elemento,valor` (filas `cola_maxima_sala`, `espera_media_sala_s`, `atendidos_puerta`, `tiempo_ocupada_puerta_s`…; y, por puerta a la calle, `primera_salida_s`, `ultima_salida_s` y `t95_puerta_s`), más las filas `media` con la media de $T_95$ y $T_100$ entre réplicas. El resumen por consola añade las tres salas con mayor cola común de cada réplica, y el panel de resultados, las ocho salas con mayor cola y las seis puertas interiores más usadas.

La interfaz reproduce las instantáneas de la réplica 0 a 0,5×, 1×, 2× o 4×. Hay dos vistas: el edificio completo en 3D y el plano de una planta (clic en la planta o su número; Esc vuelve). En el plano, cada sala dibuja dentro su cola común empezando por la cabeza (amarillo; en ocre quienes aún reaccionan) y junto a su nombre el tamaño de la cola; quien está cruzando una puerta va en blanco, y la puerta también se pinta en blanco mientras su canal está ocupado. Al pasar el ratón sobre una persona, sala o puerta aparece una tarjeta con las fórmulas del modelo ya evaluadas: la de la sala muestra sus puertas ($W$ y $s$) y su cola común con los canales ocupados ($x \/ c$); la de la persona, «En cola de «sala»» o «en servicio» junto a la siguiente puerta, su espera acumulada y, con los números, su tiempo de tramo $d / v(D)$ y su tiempo de cruce $1 / ("1,03" dot W)$ (o el `tiempo_cruce` fijo); la de la escalera desglosa $ell$ y $n$ con el perfil efectivo; la tecla H activa los textos de ayuda que explican cada cálculo. La vista 3D separa las losas la altura entre plantas $h_p$ del perfil, no el recorrido $ell$. Un menú de ajustes (`settings.rs`) permite editar los 19 parámetros de `Parameters` y las cuatro medidas del perfil de escalera ($h_p$, $c$, $H$ y $w$), agrupados en seis bloques por decisión; `probabilidad_principal` y `tiempo_cruce` admiten «auto» o vacío (`None`: logística y $1 / ("1,03" dot W)$), y un selector de país (`SettingsForm::set_country`) repone las cuatro medidas al estándar de ese país sin tocar el resto. Al aplicar se validan con las reglas del TOML (`FloorPlan::with_params`) y se vuelve a simular la réplica mostrada con la misma planta y semilla, sin escribir ningún archivo. Es la tarjeta de la que salió el caso de la persona 23 descrito arriba.

== Ejecución
El simulador se distribuye como un único ejecutable en la release del repositorio: `simulacion_desalojo` para Linux (x86_64) y `simulacion_desalojo.exe` para Windows (x86_64). No necesita instalar nada más.

```sh
./simulacion_desalojo                             # edificio.toml del directorio actual, con ventana
./simulacion_desalojo ruta/plano.toml             # otro plano
./simulacion_desalojo ruta/plano.toml --sin-interfaz   # solo resumen y CSV
```

En Windows se usa igual con `simulacion_desalojo.exe`. El primer argumento que no empieza por `--` es la ruta del plano. Si no se da, se busca `./edificio.toml`, y si tampoco existe se usa un edificio de ejemplo (5 plantas con 30 personas por planta, semilla 2026) incluido en el binario, avisando por pantalla. Cada ejecución escribe `resultados.csv` en el directorio desde el que se lanza. Con varias réplicas, la animación muestra la réplica 0.

Para compilarlo desde el código basta con Rust ≥ 1.85: `cargo build --release` dentro de `code/` deja el ejecutable en `code/target/release/simulacion_desalojo`.

== Ejecuciones realizadas
Los experimentos de @sec-experimentos están en `experiments/`, y cada carpeta tiene su `run.sh` (simula con el ejecutable, y `summarize.py` escribe `resumen.csv` y `resumen.md`) y su `README.md` con los datos de partida. Todos usan 40 réplicas por configuración, semilla base 2026 (la réplica $i$ usa 2026 $+ i$) y el modelo final tal cual; el $T_95$ y su intervalo de confianza del 95 % (t de Student) salen de las 40 réplicas.

- *E1, E3 y E4* (`experiments/e1/run.sh`, 12 escenarios sobre `bloco_a.toml`): el retardo del modelo (media 101 s, E1 a) y el de 30 s (E1 b); E3 con `probabilidad_principal = 1`; y E4 variando de uno en uno el retardo medio (141 s), $k$ (1,5 y 4), el perfil de escalera, $h_p$ (3,0 y 4,5 m), el ancho de las puertas sin ancho propio (0,8 y 1,2 m) y `tiempo_cruce = 0,93`. Cada escenario se aparta de la base E1 a en un solo valor.
- *E2* (`experiments/e2/run.sh`): una simulación por escalera (4A, 4B, 5A, 5B, 8N y 8S), con `probabilidad_principal = 1` y `retardo_media` igual a la media de la Weibull de entrada a esa escalera (tabla 18 del NIST: 147,49; 112,45; 173,01; 151,04; 208,61 y 148,12 s), con el $k = "2,3"$ del modelo.

*Qué se digitalizó y qué se supuso.* No hay planos acotados de ninguno de los dos estudios, así que los datos de entrada son una aproximación nuestra:
- *Bloco A (E1).* El plano se digitalizó a ojo de la figura 3 del artículo y se escaló con un factor uniforme para que las salas sumen 1.133 m² por planta alta (tabla 1). Una sola planta tipo (la segunda) hace de las cuatro plantas, aunque la baja real tiene 1.945 m² y un auditorio. Hay 22 salas, y las personas se reparten por las habitaciones en proporción a su área. Se usan los anchos de la tabla 2 (puertas de escalera 1,40 m; salidas de 2,00 m la principal y 1,65 m la de emergencia) y la población [78, 151, 87, 13]; las puertas de aula miden 1,00 m, un valor supuesto porque el artículo no lo da, y $h_p = 11,20 / 3 approx "3,73"$ m con el perfil español. La escalera 1 es la principal (la usó el 78,1 % de la población) y la 2, la de emergencia. No se modelan el auditorio, los ascensores, los accesos secundarios, la persona en silla de ruedas ni el personal de coordinación.
- *Edificios del NIST (E2).* Cada escalera se simula como un edificio aparte, con la población y la altura de las plantas que recorre (tabla 4 y apéndice A del NIST; alturas uniformes de 3,60; 3,96 y 3,24 m a 0,18 m por peldaño, con las medidas de huella y ancho de cada edificio). El NIST no da la población por planta: se reparte por igual entre las plantas ocupadas. La planta tipo es supuesta (dos rellanos, un pasillo y siete despachos, la del `code/edificio.toml`), no la real. No se modelan el vestíbulo de la planta 2 de 4A, las plantas de configuración especial junto a la salida ni los pasillos de transferencia; la salida a la calle está en el rellano de la planta de salida. La sensibilidad opcional (retardo de 230 s, otras $k$) no se ha hecho.
- *Perfil estadounidense (E4).* El código solo tiene el perfil de España, así que el «estadounidense» se prueba sobreescribiendo `contrahuella = 0,178`, `huella = 0,279` y `ancho = 1,12`.

*Límites.* Los resultados dependen de planos supuestos: sirven para ver si el ensamblaje se acerca a la realidad y qué piezas pesan, no para validarlo con precisión. El artículo de E1 no publica $T_95$, y el simulacro fue un único ensayo (sin intervalo de confianza), con un movimiento previo de unos 30 s.

== Resultados
Todo sale de `experiments/e1/resumen.md` y `experiments/e2/resumen.md`. Los intervalos son los del 95 % con 40 réplicas; el error de una tabla es el del modelo frente a la referencia, en %.

=== E1: Bloco A frente al simulacro y a Pathfinder
La @tab-e1 reúne $T_95$, $T_100$, el reparto entre salidas y el instante de la primera y la última persona por cada una; la @tab-e1-err, el error frente al simulacro.

#figure(
  text(size: 8pt, table(
    columns: (auto,) * 11,
    inset: 4pt,
    align: (left,) + (right,) * 10,
    table.header([*Escenario*], [*$T_95$ (s)*], [*$T_100$ (s)*], [*% princ.*], [*% emerg.*], [*1.ª princ. (s)*], [*1.ª emerg. (s)*], [*Últ. princ. (s)*], [*Últ. emerg. (s)*], [*$T_95$ princ. (s)*], [*$T_95$ emerg. (s)*]),
    [(a) retardo 101 s], [283,7 ± 4,2], [464,4 ± 20,6], [65,4 ± 0,8], [34,6 ± 0,8], [30,5 ± 2,6], [33,6 ± 2,4], [448,6 ± 21,2], [416,5 ± 17,6], [284,6 ± 5,6], [286,4 ± 7,6],
    [(b) retardo 30 s], [138,2 ± 1,5], [267,0 ± 21,5], [65,4 ± 0,8], [34,6 ± 0,8], [18,4 ± 1,3], [20,8 ± 1,0], [251,2 ± 23,0], [208,1 ± 15,0], [140,0 ± 2,1], [135,2 ± 3,7],
    [Simulacro], [—], [173], [78,1], [21,9], [19], [33], [173], [127], [—], [—],
    [Pathfinder], [—], [146,2], [59,9], [40,1], [—], [—], [146,2], [94,7], [—], [—],
  )),
  kind: table,
  caption: [E1: modelo (media ± IC 95 %, 40 réplicas) frente al simulacro y a Pathfinder (Gasparetto et al., tablas 4, 5 y 7). El artículo no da $T_95$.],
) <tab-e1>

#figure(
  text(size: 8pt, table(
    columns: (auto,) * 8,
    inset: 4pt,
    align: (left,) + (right,) * 7,
    table.header([*Escenario*], [*$T_100$ (s)*], [*1.ª princ. (s)*], [*1.ª emerg. (s)*], [*Últ. princ. (s)*], [*Últ. emerg. (s)*], [*% princ.*], [*$T_100$ frente a Pathfinder*]),
    [(a) retardo 101 s], [464,4 (+168,5 %)], [30,5 (+60,6 %)], [33,6 (+1,9 %)], [448,6 (+159,3 %)], [416,5 (+228,0 %)], [65,4 (−16,2 %)], [+217,7 %],
    [(b) retardo 30 s], [267,0 (+54,4 %)], [18,4 (−3,0 %)], [20,8 (−37,1 %)], [251,2 (+45,2 %)], [208,1 (+63,9 %)], [65,4 (−16,2 %)], [+82,7 %],
  )),
  kind: table,
  caption: [E1: valor del modelo y, entre paréntesis, error frente al simulacro (173 s de duración; 19 y 33 s de primera salida; 173 y 127 s de última; 78,1 % por la principal). La última columna es el error de $T_100$ frente a Pathfinder (146,2 s).],
) <tab-e1-err>

=== E2: edificios del NIST
#figure(
  text(size: 9pt, table(
    columns: (auto,) * 8,
    inset: 4pt,
    align: (left, right, right, right, right, center, right, right),
    table.header([*Escalera*], [*$T_95$ simulado (s)*], [*Mín.–máx. (s)*], [*$T_95$ medido (s)*], [*Error*], [*±17 %*], [*Rango NIST (s)*], [*1.ª salida (s)*]),
    [4A], [789,0 ± 16,2], [668,5–928,8], [564], [+39,9 %], [no], [474–608], [66,6],
    [4B], [763,4 ± 16,5], [670,9–870,7], [631], [+21,0 %], [no], [561–601], [54,4],
    [5A], [607,4 ± 8,3], [562,8–669,9], [601], [+1,1 %], [sí], [610–643], [56,0],
    [5B], [562,0 ± 8,1], [520,4–612,8], [587], [−4,3 %], [sí], [524–558], [54,6],
    [8N], [1092,7 ± 11,0], [1041,9–1183,7], [1043], [+4,8 %], [sí], [1139–1189], [66,7],
    [8S], [1007,9 ± 16,3], [931,4–1151,3], [922], [+9,3 %], [sí], [882–920], [60,4],
  )),
  kind: table,
  caption: [E2: $T_95$ por escalera (media ± IC 95 % de 40 réplicas) frente al medido en el simulacro (tabla 19 del NIST) y al rango de las 40 simulaciones del propio NIST (EvacuatioNZ).],
) <tab-e2>

=== E3: todos por la salida principal
Con $p_"princ" = 1$ sobre el edificio de E1, $T_95$ pasa de 283,7 ± 4,2 s a 289,8 ± 4,0 s (+6,1 s, *+2,1 %*) y $T_100$ de 464,4 ± 20,6 s a 472,8 ± 20,2 s.

=== E4: sensibilidad
#figure(
  text(size: 9pt, table(
    columns: (1.8fr, auto, auto, auto),
    inset: 4pt,
    align: (left, right, right, right),
    table.header([*Cambio sobre la base (E1 a)*], [*$T_95$ (s)*], [*Cambio (s)*], [*Cambio (%)*]),
    [Base: retardo 101 s, $k = "2,3"$, perfil español, $h_p approx "3,73"$ m], [283,7 ± 4,2], [—], [—],
    [Retardo medio 141 s], [372,6 ± 5,7], [+88,8], [+31,3 %],
    [$k = "1,5"$ del retardo], [318,4 ± 6,1], [+34,7], [+12,2 %],
    [$k = 4$ del retardo], [253,2 ± 2,6], [−30,5], [−10,7 %],
    [Perfil estadounidense (contrahuella 0,178; huella 0,279; ancho 1,12 m)], [284,1 ± 4,2], [+0,4], [+0,1 %],
    [$h_p = "3,0"$ m], [279,0 ± 4,1], [−4,7], [−1,6 %],
    [$h_p = "4,5"$ m], [288,7 ± 4,2], [+5,0], [+1,7 %],
    [Puertas sin ancho propio de 0,8 m], [284,0 ± 4,2], [+0,2], [+0,1 %],
    [Puertas sin ancho propio de 1,2 m], [283,6 ± 4,2], [−0,2], [−0,1 %],
    [Cruce fijo de 0,93 s], [284,4 ± 4,2], [+0,7], [+0,2 %],
  )),
  kind: table,
  caption: [E4: $T_95$ al cambiar un solo parámetro respecto a la base. La base usa puertas de aula de 1,0 m, así que 0,8 y 1,2 m la acotan.],
) <tab-e4>

== Comparación con el estudio
Aplicamos la regla de diagnóstico de @sec-experimentos: el reparto entre salidas apunta a la elección de salida, los primeros en salir al retardo y la duración total al movimiento. Lo que no sale directamente de las tablas está marcado como hipótesis.

*E1 (@tab-e1, @tab-e1-err).*
- *Duración total: demasiado larga.* Con el retardo del modelo, $T_100$ es de 464,4 s frente a 173 s del simulacro (+168,5 %) y 146,2 s de Pathfinder. Con retardo de 30 s baja a 267,0 s, y aun así queda un 54,4 % por encima. La última persona sale mucho después que en el simulacro (448,6 y 416,5 s frente a 173 y 127 s). Con el retardo del modelo, esa cola está dominada por el retardo: E4 lo confirma (el retardo medio es lo que más mueve $T_95$) y la Gamma con $k = "2,3"$ ya la considerábamos una cota alta de la dispersión (@sec-limitaciones). Con retardo 30 s sigue sobrando tiempo; no podemos decir cuánto de ese exceso viene de la cola del retardo y cuánto de lo supuesto en el plano.
- *Primeros en salir.* Con retardo 30 s salen a los 18,4 s por la principal (simulacro: 19 s) y a los 20,8 s por la de emergencia (33 s). Con retardo 101 s, a los 30,5 y 33,6 s. Como la primera persona depende del retardo más corto sorteado y de su camino, no discrimina bien entre las dos medias de retardo.
- *Reparto entre salidas.* El 65,4 % usa la principal frente al 78,1 % del simulacro (−16,2 %); queda más cerca del 59,9 % de Pathfinder (+9,2 %). Es el mismo con retardo 101 y 30 s: se sortea en $t = 0$ con la logística de $rho$ y no depende del retardo. La diferencia apunta a la elección de salida: la logística sale de oficinas de una o dos plantas y de solo tres puntos (@sec-limitaciones), y además nuestro plano es una digitalización aproximada.

*E3.* $T_95$ sube un 2,1 % (289,8 frente a 283,7 s), no el ≈ 20 % que esperábamos si el modelo era coherente con Sagun sin penalización (#D(11)): la expectativa *no se cumple*. En la base, las dos puertas tienen un $T_95$ casi igual (284,6 y 286,4 s), y E4 muestra que el ancho de las puertas, el cruce fijo, $h_p$ y el perfil de escalera casi no mueven $T_95$ (de −1,6 % a +1,7 %). Hipótesis, sin contrastar con otro edificio: en este edificio las puertas y la escalera no son el cuello de botella y sí lo es el retardo, así que juntar a todos en una escalera casi no lo alarga.

*E2 (@tab-e2).* 4 de las 6 escaleras caen dentro del ±17 %: 5A (+1,1 %), 5B (−4,3 %), 8N (+4,8 %) y 8S (+9,3 %). Las dos del edificio 4 se pasan: 4A en +39,9 % y 4B en +21,0 %, y el mínimo de las 40 réplicas de cada una (668,5 y 670,9 s) ya supera el $T_95$ medido. Ninguna media simulada cae dentro del rango de las simulaciones del NIST (en 5A, 607,4 s frente a 610–643 s, queda muy cerca). Hipótesis: en el edificio 4 no se modelan el vestíbulo de 4A ni las plantas de 30 peldaños junto a la salida, y el reparto uniforme de la población es nuestro; no lo hemos probado. La sensibilidad al retardo de cada escalera (retardo de 230 s, otras $k$) no se ha hecho.

*E4 (@tab-e4).* Con diferencia, lo que más mueve $T_95$ es el retardo: la media de 141 s lo sube un 31,3 %, y $k$ lo cambia un +12,2 % ($k = "1,5"$, más disperso) y un −10,7 % ($k = 4$). El perfil de escalera (+0,1 %), $h_p$ (−1,6 % y +1,7 %), el ancho de las puertas (±0,1 %) y el cruce fijo (+0,2 %) casi no cambian nada, dentro del intervalo de confianza de la base (±4,2 s).


= Conclusiones y trabajo futuro
*Pregunta principal (@sec-pregunta).* ¿Puede un simulador construido a partir de varias fuentes determinar de forma realista el tiempo de salida? Con lo medido, *solo en parte*:
- En edificios altos (E2), $T_95$ está dentro del ±17 % del NIST en 4 de 6 escaleras, con la planta supuesta y sin conocer la población por planta. Es el listón de las simulaciones del propio NIST, pero se pasa en las dos escaleras del edificio 4 (+39,9 % y +21,0 %).
- En el edificio bajo (E1), la duración total es demasiado larga frente al simulacro (464 s frente a 173 s; 267 s con retardo 30 s) y el reparto entre salidas se aparta (65,4 % frente a 78,1 %). Lo primero señala al movimiento y al retardo, y lo segundo a la elección de salida (hipótesis, @sec-limitaciones).
- E3 no reproduce el +20 % de Sagun (+2,1 %).
- E4 dice que el modelo depende sobre todo del retardo (media y $k$), y casi nada de la escalera, la altura, el ancho de las puertas o el tiempo de cruce.

No hemos probado que el ensamblaje de fuentes sea coherente: los experimentos solo lo confirman en parte y se apoyan en planos y poblaciones supuestos.

*Trabajo futuro.*
- Contrastar la cola del retardo (Gamma con $k = "2,3"$, media 101 s) con otro edificio, por ser lo que más pesa en $T_95$ y en la duración total.
- Revisar la elección de salida con el reparto de E1 y con más oficinas.
- Repetir E2 con la sensibilidad al retardo de cada escalera y modelando el vestíbulo y las plantas especiales del edificio 4.
- Usar planos acotados en lugar de digitalizados a ojo.
- Añadir más países además de España: el perfil estadounidense de E4 es hoy un override.


#bibliography("bibliografia.yml", title: "Referencias", style: "chicago-notes")


= Parte III: Cambios respecto al modelado inicial
Esta parte recoge qué ha cambiado respecto al modelado inicial y, sobre todo, qué nos hizo darnos cuenta y cambiarlo. En cada apartado, las citas muestran lo que decía antes; la justificación de lo que hay ahora está en el registro de decisiones (Parte II). Los cambios que responden a un mismo motivo se agrupan bajo un solo título, aunque toquen varios apartados. La línea «Afecta a» enlaza con el lugar donde ya está aplicado.

== De un rectángulo a un grafo <cambio-grafo>
#antes[Entrada: $N_f$, $N_p$, dimensiones de la planta $L times A$, posiciones de las dos salidas, $ell$, $p_"princ"$, factor de penalización $f_"princ" = "1,2"$, $v_0$, $mu$, $alpha$ y $beta$.]
#antes[El tamaño de las plantas y el número de habitaciones vendrá dado por el usuario final, pero las rutas que siguen las personas en el modelo serán en línea recta, por lo que el tiempo vendrá dado por esa línea hacia la salida.]
#antes[Posición en la planta: uniforme en el rectángulo de la planta.]
#antes[Camina en línea recta hasta la entrada de la escalera de la salida elegida. Su velocidad baja si hay mucha densidad de gente en la planta.]
*Qué nos hizo cambiar.* Al plantearnos un simulador que parta de la estructura detallada de los planos, vimos que un rectángulo con rutas en línea recta no permite hablar de habitaciones, pasillos ni puertas, ni calcular la densidad por zona. De ahí salió el grafo, y el resto cambió en cadena: el edificio pasa a describirse con la altura $h$ (de ella sale $ell$; después cambió, ver @cambio-longitud-escalera), el ancho de puerta $W$ y el grafo de cada planta; las personas aparecen en habitaciones y no en un punto cualquiera del rectángulo; y el camino pasa a ser el más corto (Dijkstra), ya no una recta. Los parámetros de penalización y de Hawkes dejan de ser entrada (ver los cambios de elección de salida y de congestión más abajo).
#afecta(dd(1, 2, 3, 7), [@sec-modelo], [@tab-elementos])

== La velocidad pasa a depender del nodo <cambio-velocidad>
#antes[$v = v_0 (1 - "0,266" D)$ si $D > "0,54"$ pers/m², y $v = v_0$ si no, con $v_0 = "1,2"$ m/s y $D$ la densidad de la planta.]
#antes[Hay cinco tipos de sucesos.]
#antes[Llegada a la puerta: reloj $= R_i + d_i / v_i + t_"esc,i"$. Salida por la puerta: reloj $>=$ instante de la siguiente salida de Hawkes.]
*Qué nos hizo cambiar.* Con nodos, la densidad se calcula por nodo y cambia con el tiempo, y un único $v_i$ fijado al terminar la reacción dejaba de ser coherente. Por eso se añade el suceso _Llegada a nodo_, que recalcula $D$ y $v$ en cada paso de la ruta, y el tiempo hasta la puerta pasa a ser la suma de los tramos. Al reescribir la fórmula vimos además que era discontinua: justo por encima de $D = "0,54"$ daba unos $"1,03"$ m/s, un salto de casi un 14 % desde $"1,2"$ m/s. Con 1,4 en el término lineal es continua#nist[ec. 1, p. 34 y ec. 25, p. 111]: es la constante de 84 m/min que da el SFPE para pasillos y puertas.
#afecta(dd(8), [@tab-sucesos], [@sec-recorrido (paso 4)], [@tab-funciones])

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

== La sala es el servicio y las puertas, sus canales <cambio-cola-comun>
#antes(de: [versión anterior del documento])[Cada puerta del camino es un canal de la sala que deja: si está ocupada espera su turno (FIFO) junto a ella y la cruza en un tiempo $s$ que depende de su ancho.]
#antes(de: [versión anterior del documento])[*Colas.* Una cola FIFO por cada puerta (canal).]
#antes(de: [versión anterior del documento])[*Puerta.* Canal de capacidad 1 de la sala que se deja, con cola FIFO y tiempo de paso constante $s = 1 / ("1,03" dot W)$.]
#antes(de: [versión anterior del documento])[Fin de tramo: \[...\] Si está ante una puerta, entra en su cola (y la cruza si está libre).]
*Qué nos hizo cambiar.* Al revisar cómo esperaba la gente vimos que habíamos puesto una cola FIFO en cada puerta, y eso no es lo que queríamos modelar: el servicio es la propia sala, y cada puerta solo representa la capacidad que tiene la sala para procesar a las personas que hay dentro. Es como una heladería: el servicio es el mostrador (la sala), con una única cola común (las personas que hay en la sala), y detrás hay $X$ empleados que pueden atender hasta $X$ clientes a la vez (las puertas, cada una a un cliente); no tienen por qué trabajar todos. Por eso la cola pasa a ser una por sala, ordenada por el instante en que cada persona llega a la puerta por la que sale, y se atiende al primero cuya puerta de ruta esté libre: quien tiene su puerta ocupada conserva su puesto y pasa el siguiente, así que se respeta la ruta de cada uno. El recorrido hasta la puerta, $d / v(D)$, se anda antes de entrar en la cola y no ocupa a ningún empleado; cada empleado tarda lo que la persona en cruzar la puerta, $1 / ("1,03" dot W)$. Un paso no es un empleado: salir por él no ocupa canal ni hace cola, y solo cuesta su recorrido. Con ello hay un suceso condicional nuevo, el Inicio de servicio, y el antiguo Fin de cruce pasa a ser el Fin de servicio. Como la ruta de cada persona está fijada, las puertas atienden en el mismo orden que con una cola por puerta: el cambio está en cómo se entiende y se mide la espera, que ahora se recoge por sala.

== La escalera se mide por su recorrido, no por su altura <cambio-longitud-escalera>
#antes(de: [versión anterior del documento])[Entrada: \[...\] altura $h$ (de ella sale la longitud de escalera por planta $ell$) \[...\] Para las escaleras cada tramo mide $ell = h/(N-1)$, porque consideramos que la escalera empieza desde el suelo de la planta más alta hasta el suelo del bajo.]
*Qué nos hizo cambiar.* Al revisar cómo calcula el NIST la velocidad en escalera vimos que divide la distancia recorrida (los peldaños en diagonal y un arco en cada rellano) entre el tiempo#nist[sec. 3.3 y 4.1.4, pp. 45 y 60]. Una planta media son entre 9 y 10,5 m de recorrido, frente a unos 3,5 m de altura: con $ell = h / (N_f - 1)$ la escalera salía unas tres veces más rápida de lo que debería, y además con $N_f = 1$ se dividía entre 0. Calcular el recorrido con el método del NIST exige conocer la escalera, pero pedir siempre las medidas de los peldaños complica preparar las pruebas y mete un error que va directo al resultado. Por eso el usuario puede darlas y, si no, se usan las de la norma del país; por ahora solo España (CTE DB-SUA y RD 486/1997).
#afecta(dd(1, 16), [@tab-variables], [@tab-funciones])

== La velocidad en escalera se ajusta a la media armónica <cambio-escalera>
#antes[Escalera: longitud $f dot ell$, velocidad Normal(0,44; 0,19).]
*Qué nos hizo cambiar.* Al revisar cómo calcula el NIST sus velocidades vimos que 0,44 m/s es una media armónica: la velocidad que, aplicada a la distancia media, da el tiempo medio en la escalera; y su 0,19 es la desviación respecto a esa media#nist[sec. 4.1.4 y apéndice B]. Sorteando una Normal de media 0,44, la media armónica de lo sorteado quedaba en 0,36 m/s, así que el tiempo medio en escalera salía un 21 % más largo que el del NIST. Los parámetros de la Normal pasan a ajustarse por momentos a la media armónica y a la desviación tal como las define el NIST: $mu = "0,51"$ y $sigma = "0,18"$.
#afecta(dd(9), [@tab-dist], [@fig-modelo])
#afecta(dd(2, 12), [@sec-recorrido (pasos 4 y 6)], [@tab-funciones], [@tab-elementos], [@sec-modelo], [@tab-variables], [@tab-sucesos], [@sec-limitaciones])

== Pregunta principal y experimentos <cambio-experimentos>
#antes[¿Cuánto cambia el tiempo si todos usan la salida principal (frente al reparto 70/30)?]
#antes[¿Importa que las salidas por la puerta sean en rachas, o bastaría un flujo constante con la misma media? (E5: Hawkes frente a Poisson con la misma intensidad media.)]
#antes[E2: $p_"princ" in {0; "0,3"; "0,5"; "0,7"; "0,9"; 1}$.]
*Qué nos hizo cambiar.* Dos cosas. Primero, $p_"princ"$ ya no es un parámetro sino una función de $rho$, y sin Hawkes no tiene sentido comparar rachas con Poisson, así que esas preguntas dejan de tener sentido tal como estaban. Segundo, al repasar el conjunto nos dimos cuenta de que el modelo es un ensamblaje de fuentes distintas que dábamos por coherentes entre sí sin haberlo comprobado. La pregunta principal pasa a ser si el simulador reproduce de forma realista el tiempo de salida de un edificio dada su estructura, y los experimentos pasan a comparar el modelo con simulacros reales (@sec-experimentos).
#afecta([@sec-pregunta], [@sec-experimentos])

== Papel de las fuentes <cambio-fuentes>
#antes[Con simulaciones en EXODUS, que todos usen la puerta principal alarga la evacuación en torno a un 20 %. (Además, el estudio de Kuligowski 2010 respaldaba el 70 % de puerta principal.)]
*Qué nos hizo cambiar.* Al cambiar los parámetros, cada fuente pasó a tener otro papel. Se añaden a la lista Galea (ya citado en el texto, pero ausente de ella) y VTT 2562, que aporta el flujo de las puertas. El +20 % de Sagun ya no se interpreta como retardo de la puerta, y Kuligowski 2010 queda como contexto porque su 70 % y su espera de 10,4 min ya no intervienen. Sagun se mantiene, con otro papel: la elección de salida. Averill y Galea quedan como contexto, porque sus porcentajes de acciones previas y su coste por acción ya no fijan ningún parámetro; la media del retardo pasa a salir de Gwynne (2007), recogido por el NIST.
#afecta([@sec-intro])
