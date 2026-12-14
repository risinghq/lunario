#let data = json("/data.json")
#let year = str(data.year)

#set document(title: "Calendario Astronómico " + year)
#set text(font: "Libertinus Serif", size: 10pt, lang: "es", region: "PE")
#set par(justify: true)
#set page(
  paper: "a4",
  margin: (x: 2cm, top: 2.2cm, bottom: 2cm),
)
#set heading(numbering: "1.1", supplement: [capítulo])
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  set text(size: 18pt)
  block(below: 1.2em, it)
}
#show heading.where(level: 2): set text(size: 13pt)
#show heading.where(level: 2): set block(above: 1.8em, below: 0.9em)

#let line-color = luma(170)
#set table(
  stroke: none,
  inset: (x: 5pt, y: 2.6pt),
)
#set table.hline(stroke: 0.6pt)
#show table: set text(size: 8.5pt, number-width: "tabular")
#show table: set par(justify: false)
#show figure.where(kind: table): set figure.caption(position: top)
#show figure.where(kind: table): set block(breakable: true)
#show figure.caption: set text(size: 9pt)
#show figure: set block(above: 1.2em, below: 1.4em)
#set figure(numbering: n => str(counter(heading).get().first()) + "." + str(n))
#show heading.where(level: 1): it => {
  counter(figure.where(kind: table)).update(0)
  counter(figure.where(kind: image)).update(0)
  it
}

// `align` takes one letter for each column: l, c or r.
#let rows-table(heads, rows, align) = {
  let sides = (l: left, c: center, r: right)
  table(
    columns: heads.len(),
    align: align.clusters().map(letter => sides.at(letter)),
    table.hline(),
    table.header(..heads.map(head => strong(head)), table.hline()),
    ..rows.flatten(),
    table.hline(),
  )
}

#let numbered(title, body) = figure(body, caption: title, kind: table, supplement: "Cuadro")

// Moves to the next page instead of splitting.
#let whole(body) = block(breakable: false, width: 100%, body)

#let drawing(path, title) = whole(figure(image(path), caption: title, supplement: "Figura"))

// A long narrow table runs down two columns of the page.
#let long-table(title, heads, rows, align) = {
  let half = calc.ceil(rows.len() / 2)
  numbered(title, grid(
    columns: (auto, auto),
    column-gutter: 1.6em,
    rows-table(heads, rows.slice(0, half), align),
    rows-table(heads, rows.slice(half), align),
  ))
}

#let short-table(title, heads, rows, align) = whole(numbered(title, rows-table(heads, rows, align)))

#let dated-table(title, heads, rows, align) = {
  if rows.len() > 30 { whole(long-table(title, heads, rows, align)) } else { short-table(title, heads, rows, align) }
}

// Portada e índice.
#page(numbering: none)[
  #v(1fr)
  #align(center)[
    #text(size: 30pt, weight: "bold")[Calendario Astronómico]
    #v(0.4em)
    #text(size: 54pt)[#year]
    #v(1.5em)
    #text(size: 12pt)[Sol, Luna, planetas, eclipses y lluvias de meteoros, \ con horas en tiempo universal y en hora del Perú]
  ]
  #v(2fr)
]

#set page(
  numbering: "1",
  header: align(right, text(size: 8pt, fill: luma(90))[Calendario Astronómico #year]),
)
#counter(page).update(1)

#outline(depth: 2)

= Introducción

Este calendario reúne los fenómenos astronómicos del #year: los del Sol, la Luna, los planetas, las estrellas brillantes cercanas a la eclíptica y las principales lluvias de meteoros. Sirve para saber qué ocurre en el cielo, qué día y a qué hora.

Casi todo se aprecia a simple vista. Las excepciones son Urano, que se ve con binoculares, y Neptuno, que necesita un telescopio pequeño o binoculares potentes.

Si solo quiere saber qué ocurre en una fecha, vaya al @cielo: allí están todos los fenómenos en orden, día por día. Los capítulos anteriores dan los detalles de cada tipo.

== Cómo leer las horas

Las horas están en tiempo universal (UT). Para pasarlas a la hora del Perú, reste 5 horas. Si el resultado es menor que cero, el fenómeno ocurre la noche del día anterior en el Perú. El @cielo muestra las dos horas. Los cuadros del Sol cenital y anticenital, y las horas para ver las lluvias de meteoros, ya están en hora del Perú.

== Cómo leer las posiciones

La ascensión recta (α) y la declinación (δ) ubican un astro en el cielo, como la longitud y la latitud ubican un lugar en la Tierra. La ascensión recta se mide en horas, minutos y segundos. La declinación se mide en grados, y es positiva al norte del ecuador celeste.

Las posiciones son geocéntricas: corresponden a un observador en el centro de la Tierra. Desde la superficie, la Luna puede verse hasta casi un grado más allá de la posición indicada. La diferencia es mucho menor para los demás astros.

= El Sol

== Efemérides del Sol

El @ephemeris da la posición aparente del centro del Sol para cada día del año a las 00:00 UT, y su distancia a la Tierra (d) en unidades astronómicas. Una unidad astronómica (UA) equivale a 149 597 870.7 km.

== Equinoccios y solsticios

En los equinoccios el Sol cruza el ecuador celeste. En los solsticios llega a su mayor declinación, al norte en junio y al sur en diciembre. En el hemisferio sur, el equinoccio de marzo da inicio al otoño, el solsticio de junio al invierno, el equinoccio de septiembre a la primavera y el solsticio de diciembre al verano.

#short-table(
  [Equinoccios y solsticios del #year.],
  ([Fenómeno], [Fecha], [Hora (UT)]),
  data.sun.seasons,
  "lrr",
)

== Perihelio y afelio

La órbita de la Tierra es una elipse. La Tierra pasa por el perihelio cuando está más cerca del Sol, y por el afelio cuando está más lejos.

#short-table(
  [Perihelio y afelio del #year.],
  ([Fenómeno], [Fecha], [Hora (UT)], [Distancia (UA)]),
  data.sun.apsides,
  "lrrr",
)

== Sol cenital y anticenital

Entre los trópicos, el Sol pasa dos veces al año casi exactamente sobre nuestras cabezas. Ese mediodía un poste vertical casi no hace sombra. Es el Sol cenital. Dos veces al año ocurre también lo contrario: a medianoche, el Sol pasa casi exactamente bajo nuestros pies. Es el Sol anticenital.

Los cuadros dan la fecha y la hora del Perú en que el Sol cruza el meridiano de cada ciudad, y qué tan lejos queda (z) en ese momento: del cenit, el punto justo encima de nosotros, en el primer cuadro, y del nadir, el punto opuesto, en el segundo.

#let passages(title, rows) = short-table(
  title,
  ([Ciudad], [Fecha], [Hora], [z], [Fecha], [Hora], [z]),
  rows,
  "lrrrrrr",
)

#passages([Sol cenital en ciudades del Perú, en hora del Perú.], data.sun.zenith)
#passages([Sol anticenital en ciudades del Perú, en hora del Perú.], data.sun.nadir)

#pagebreak()
#long-table(
  [Posición del Sol a las 00:00 UT de cada día del #year.],
  ([Fecha], [α (h m s)], [δ (° ′ ″)], [d (UA)]),
  data.sun.days,
  "lrrr",
) <ephemeris>

= La Luna

== Fases de la Luna

La fase depende de la posición de la Luna respecto del Sol. En luna nueva ambos están en la misma dirección. En luna llena están en direcciones opuestas. En los cuartos vemos iluminada la mitad del disco.

El cuadro da también la distancia entre los centros de la Tierra y la Luna, y el diámetro con que se ve la Luna, en minutos de arco.

#let moon-heads = ([Fecha], [Hora (UT)], [Distancia (km)], [Diámetro (′)])

#short-table([Fases de la Luna en el #year.], ([Fase], ..moon-heads), data.moon.phases, "lrrrr")

== Perigeos y apogeos

La Luna gira alrededor de la Tierra en una elipse. En el perigeo está más cerca de nosotros y se ve más grande. En el apogeo está más lejos y se ve más pequeña.

#short-table(
  [Perigeos y apogeos de la Luna en el #year.],
  ([Punto], ..moon-heads),
  data.moon.apsides,
  "lrrrr",
)

== Superlunas y microlunas

Una superluna es una luna llena que ocurre cerca del perigeo. Una microluna es una luna llena que ocurre cerca del apogeo. Este calendario usa la definición de Fred Espenak. El valor F va de 0 a 1 e indica qué tan cerca está la Luna del perigeo, en el cuadro de superlunas, o del apogeo, en el de microlunas. Es superluna o microluna cuando F es 0.9 o más.

#let full-moons(name, superlative, moons) = {
  if moons.rows.len() == 0 [
    En el #year no hay #name.
  ] else [
    #short-table([#upper(name.first())#name.slice(1) del #year.], (..moon-heads, [F]), moons.rows, "rrrrr")
    La #superlative del año es la del #moons.extreme.
  ]
}

#full-moons("superlunas", "mayor", data.moon.supermoons)

#full-moons("microlunas", "menor", data.moon.micromoons)

= Eclipses

En un eclipse de Sol la Luna pasa entre la Tierra y el Sol. Es total donde la Luna cubre todo el disco, anular donde deja ver un anillo, y parcial donde solo cubre una parte. En un eclipse de Luna es la Tierra la que se interpone, y su sombra cae sobre la Luna. Esa sombra tiene dos zonas: la umbra, donde no llega luz directa del Sol, y la penumbra, donde llega una parte. El eclipse es total si la Luna entra entera en la umbra, parcial si entra una parte, y penumbral si solo cruza la penumbra. Un eclipse penumbral es muy tenue y cuesta notarlo a simple vista.

*Nunca mire el Sol sin un filtro certificado para observación solar (norma ISO 12312-2).* Los lentes de sol comunes, las radiografías y los vidrios ahumados no protegen la vista. Los eclipses de Luna se pueden mirar sin ninguna protección.

#let eclipse-name(eclipse) = [Eclipse #eclipse.kind de #eclipse.body]

#if data.eclipses.len() == 0 [
  En el #year no hay eclipses.
] else {
  short-table(
    [Eclipses del #year.],
    ([Eclipse], [Fecha], [Máximo (UT)], [Visibilidad]),
    data.eclipses.map(eclipse => (
      eclipse-name(eclipse),
      eclipse.day,
      eclipse.maximum,
      eclipse.visibility,
    )),
    "lrrl",
  )
  [
    La columna de visibilidad considera Iquitos, Trujillo, Lima, Cusco y Tacna. En los cuadros siguientes, P1 y P4 son el primer y el último contacto de la penumbra con la Tierra, si el eclipse es de Sol, o con la Luna, si es de Luna. U1 y U4 son los de la umbra. Entre los contactos 2 y 3 la sombra cabe entera en la Tierra, o la Luna cabe entera en la sombra. "No aplicable" indica que ese contacto no ocurre.

    Si el eclipse se ve en el Perú, otro cuadro da las horas en que se ve desde cada ciudad. En un eclipse de Luna son las horas en que la Luna está en la umbra, o en la penumbra si no llega a la umbra. Un asterisco (\*) indica que a esa hora el Sol o la Luna sale o se pone con el eclipse en curso. La magnitud dice qué parte del diámetro del Sol cubre la Luna, o qué parte del diámetro de la Luna está en la sombra. La magnitud y la altura sobre el horizonte son las del máximo que se ve desde la ciudad.
  ]
  if data.eclipses.any(eclipse => eclipse.body == "Sol") [
    == Cómo leer los mapas de los eclipses de Sol

    El mapa muestra la Tierra desde el espacio, con el lugar del máximo en el centro, marcado con un asterisco. El eclipse se ve dentro de la zona celeste. Las líneas azules unen los lugares con la misma magnitud máxima. Las líneas verdes unen los lugares donde el máximo ocurre a la misma hora. Las dos se trazan solo donde el máximo ocurre con el Sol sobre el horizonte. La franja roja es donde el eclipse es anular, y la azul oscura, donde es total. P1 y P4 marcan dónde toca la Tierra la penumbra por primera y por última vez.
  ]
  if data.eclipses.any(eclipse => eclipse.body == "Luna") [
    == Cómo leer las figuras de los eclipses de Luna

    La primera figura muestra el paso de la Luna por la sombra de la Tierra, como se ve en el cielo con el norte arriba y el este a la izquierda. El círculo gris es la penumbra y el rojo es la umbra. Los círculos pequeños son la Luna en cada contacto y en el máximo.

    La segunda muestra desde dónde se ve. Cada curva une los lugares donde la Luna sale o se pone en el momento de un contacto. En la zona clara se ve todo el eclipse, y en la más oscura no se ve nada. En las zonas intermedias la Luna sale o se pone con el eclipse en curso. El asterisco marca el lugar que tiene la Luna en el cenit durante el máximo.
  ]
}

#for eclipse in data.eclipses { whole[
  == #eclipse-name(eclipse) del #eclipse.long_day

  #eclipse.visibility. El máximo ocurre a las #eclipse.maximum UT.

  #short-table(
    [Circunstancias del eclipse #eclipse.kind de #eclipse.body del #eclipse.long_day.],
    ([Parámetro], [Valor]),
    eclipse.rows + eclipse.durations.map(((contacts, length)) => ("Duración " + contacts, length)),
    "ll",
  )

  #if eclipse.cities != none {
    short-table(
      [El eclipse en ciudades del Perú, el #eclipse.cities.day en hora del Perú.],
      ([Ciudad], [Comienza], [Máximo], [Termina], [Magnitud], [Altura]),
      eclipse.cities.rows,
      "lrrrrr",
    )
  }
]
  if eclipse.body == "Sol" {
    drawing(eclipse.map)[Dónde se ve el eclipse #eclipse.kind de Sol del #eclipse.long_day. Horas en UT.]
  } else {
    whole[
      #drawing(eclipse.shadow)[La Luna y la sombra de la Tierra en el eclipse del #eclipse.long_day.]
      #drawing(eclipse.map)[Dónde se ve el eclipse #eclipse.kind de Luna del #eclipse.long_day.]
    ]
  }
}

= Configuraciones planetarias

== Conjunciones

Dos astros están en conjunción cuando tienen la misma ascensión recta. En esos momentos suelen verse cerca uno del otro en el cielo.

Las columnas dan la ascensión recta común (α) y la separación en declinación (θ), en grados. La letra N indica que el planeta o la estrella de la fila está al norte del astro que da nombre al cuadro. La letra S indica que está al sur.

Mercurio y Venus tienen dos tipos de conjunción con el Sol. En la inferior pasan entre la Tierra y el Sol. En la superior pasan por detrás del Sol. Cerca de una conjunción con el Sol el planeta no se puede observar.

#short-table(
  [Conjunciones de los planetas con el Sol.],
  ([Fecha], [Hora (UT)], [Planeta], [Tipo], [α (h m s)], [θ (°)]),
  data.conjunctions.sun,
  "rrllrr",
)

#let conjunction-table(title, other, rows) = dated-table(
  title,
  ([Fecha], [Hora], other, [α (h m s)], [θ (°)]),
  rows,
  "rrlrr",
)

#conjunction-table([Conjunciones de los planetas con la Luna. Horas en UT.], [Planeta], data.conjunctions.moon_planets)
#conjunction-table([Conjunciones de las estrellas con la Luna. Horas en UT.], [Estrella], data.conjunctions.moon_stars)
#for (body, rows) in data.conjunctions.planets {
  conjunction-table([Conjunciones de planetas y estrellas con #body. Horas en UT.], [Astro], rows)
}

== Oposiciones

Un planeta está en oposición cuando su ascensión recta difiere en 12 horas de la del Sol. Es la mejor época para observarlo: está cerca de la Tierra, brilla más y se ve toda la noche.

#if data.oppositions.len() == 0 [
  En el #year no hay oposiciones.
] else {
  short-table(
    [Oposiciones del #year.],
    ([Fecha], [Hora (UT)], [Planeta], [α del planeta], [α del Sol]),
    data.oppositions,
    "rrlrr",
  )
}

== Máximas elongaciones

Mercurio y Venus siempre se ven cerca del Sol. La máxima elongación es el momento en que más se alejan de él, y γ es el ángulo que los separa. Si la elongación es este, el planeta se ve al anochecer. Si es oeste, se ve antes del amanecer.

#short-table(
  [Máximas elongaciones del #year.],
  ([Fecha], [Hora (UT)], [Planeta], [Dirección], [γ (°)]),
  data.elongations,
  "rrllr",
)

== Máximos acercamientos

Dos astros no siempre están más cerca en el momento de su conjunción. El máximo acercamiento es el momento en que el ángulo entre ellos (ε) es menor. Los cuadros solo muestran acercamientos de 10° o menos.

#for (body, rows) in data.approaches {
  let title = if body == "Luna" [Máximos acercamientos de los planetas a la Luna. Horas en UT.] else [Máximos acercamientos a #body. Horas en UT.]
  dated-table(title, ([Fecha], [Hora], [Astro], [ε (°)]), rows, "rrlr")
}

== Ocultaciones

Una ocultación ocurre cuando la Luna pasa delante de un planeta o una estrella y lo tapa. El astro desaparece por un borde de la Luna y reaparece por el otro. Cada ocultación se ve solo desde una parte de la Tierra.

El máximo es el momento en que la línea que une el astro con la Luna pasa más cerca del centro de la Tierra. La columna de visibilidad considera Iquitos, Trujillo, Lima, Cusco y Tacna. Una ocultación es visible si el astro desaparece o reaparece sobre el horizonte y con el Sol ya puesto.

#short-table(
  [Ocultaciones del #year.],
  ([Fecha], [Máximo (UT)], [Astro], [Visibilidad]),
  data.occultations.rows,
  "rrll",
)

#if data.occultations.seen.len() > 0 [
  Los cuadros siguientes dan las horas en las ciudades que ven cada ocultación.
]

#for occultation in data.occultations.seen {
  short-table(
    [Ocultación de #occultation.object en ciudades del Perú, el #occultation.day en hora del Perú.],
    ([Ciudad], [Desaparece], [Reaparece]),
    occultation.rows,
    "lll",
  )
}

= Lluvias de meteoros

Una lluvia de meteoros ocurre cuando la Tierra cruza los restos que dejó un cometa o un asteroide en su órbita. Los meteoros, o estrellas fugaces, parecen salir todos de un mismo punto del cielo, llamado radiante.

El cuadro da la fecha del máximo en UT, el intervalo en que la lluvia está activa, la posición del radiante (α y δ, en grados) y la tasa horaria cenital (R). R es el número de meteoros por hora que se verían con un cielo muy oscuro y el radiante en lo más alto. Lo normal es ver bastantes menos.

La última columna da las horas de la noche más cercana al máximo en que el radiante está sobre el horizonte de Lima, en hora del Perú. El cielo puede tener aún luz del crepúsculo al comienzo o al final.

#short-table(
  [Lluvias de meteoros del #year.],
  ([Lluvia], [Máximo], [Intervalo], [α (°)], [δ (°)], [R], [En Lima, hora del Perú]),
  data.meteors,
  "lrlrrrl",
)

= El cielo en el #year <cielo>

Todos los fenómenos del año en orden. La fecha es la del tiempo universal. Un asterisco (\*) indica que en el Perú aún es el día anterior.

#for (month, days) in data.days {
  block(above: 1.6em, below: 0.6em, sticky: true, text(size: 12pt, weight: "bold")[#month])
  table(
    columns: (4.6em, 3.6em, 3.8em, 1fr),
    align: (left, right, right, left),
    table.hline(),
    table.header([*Fecha*], [*UT*], [*Perú*], [*Fenómeno*], table.hline()),
    ..for (day, events) in days {
      if events.len() == 0 { (day, [], [], []) }
      if events.len() > 0 { (table.cell(rowspan: events.len(), breakable: false, day),) }
      events.flatten()
      (table.hline(stroke: 0.3pt + line-color),)
    },
  )
}

= Fuentes y método

Las posiciones del Sol, la Luna y los planetas provienen de las efemérides DE440 del Jet Propulsion Laboratory (JPL) de la NASA. El programa usa un extracto de DE440 preparado para este calendario. Las posiciones de las estrellas provienen del catálogo Hipparcos, en la reducción de Floor van Leeuwen (2007).

Las fechas, los radiantes y las tasas de las lluvias de meteoros provienen del calendario de la International Meteor Organization (IMO).

El método y la organización del calendario siguen el trabajo de Vera Cervantes, Fabián Vásquez y Gonzales Quevedo, publicado en la _Revista de Investigación de Física_ 29(1), 2026, #link("https://doi.org/10.15381/rif.29i1.31971")[doi:10.15381/rif.29i1.31971]. El programa vuelve a calcular todos los valores.

Los eclipses se calculan a partir de las mismas efemérides y se compararon con los catálogos de Fred Espenak (Goddard Space Flight Center, NASA). Las costas de los mapas provienen de Natural Earth.

Las horas en UT son horas UTC. El último segundo intercalar se añadió al final del 2016, y se supone que no habrá otros.

Este documento fue generado con `lunario`.
