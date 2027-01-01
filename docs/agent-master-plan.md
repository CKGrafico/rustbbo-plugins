# AGENT — plan maestro super detallado

Última actualización: 2027-01-01 · PR plugin #33 en draft · 30 tests en verde en el plugin · PR cliente #58 abierta (loopback) · hechos: dataset de historia citado (F5), recetas wired validadas por tests (F6), botón «Otra idea», piezas que faltan, aviso de puerta bloqueada y captura 900×600 de la ventana.

## 0. Decisiones que sellan el plan

1. **Nombre**: Agent (ya renombrado de Aideas; package, comandos, textos, README, icono).
2. **No reimplementamos lo que ya hacen otros plugins.** Agent no hace Robosort-sorter, ni Ezbuilder/Presets-builder, ni market-watch-alerts, ni trade-calculator, ni trax, ni macros, ni hplus, ni friend-folders, ni message-logger, ni word-alert. Eso es de esos plugins. Agent **complementa** donde no llegan o los **invoca** cuando exista consentimiento (ver §7).
3. **Nunca envía chat** (sin permiso `speak`), no habla con gente.
4. **Confirmaciones con botones dentro de su chat** (el clic en su ventana vale como gesto del jugador para las puertas del cliente: `floor`, `read_clipboard`…).
5. **Mercadillo seguro**: vender/reformar, solo con confirmación previa y permiso dedicado (propuesta §8), nunca por `packets` crudo.
6. **La interop con otros plugins es una PROPUESTA a upstream**, opt-in (los plugins deben aceptar la comunicación), y Agent debe funcionar igual aunque la rechacen.

---

## 1. Principios / líneas rojas

- Estilo Habbo 1:1 en lo visual (fuentes, skins, ventanas), rendimiento mejor que el original.
- Sin heurísticas ni datos inventados: cada valor, precio y layout salen del hotel, la gamedata o una fuente citada; lo que no se sabe, se dice que no se sabe.
- Aislamiento y privacidad: a OpenCode van el mensaje, la sala, el inventario/BC si se activa, el furni bajo el puntero y el suelo; nunca nombre, chat, mensajes, tickets ni cookies.
- Permisos mínimos y declarados; el jugador los lee en rojo al instalar; `cargo plugin check` verifica que lo que se usa coincide con lo declarado.
- Una sola versión de cada cosa en el código; nada duplicado.
- Todo en español para el usuario; commits en inglés ASCII, tipo conventional.

---

## 2. Mapa del ecosistema (para no pisar a nadie)

| Plugin | Qué hace (no lo duplicamos) | Cómo interactúa Agent |
|---|---|---|
| Presets | guardar/construir presets con wired | exporta el JSON; con interop (§7) abre Presets / pega |
| Ezbuilder (easy-build) | exportar/importar, mover grupos, reemplazar patrones | exporta el JSON; interop → `:ez` |
| BuildKit | valores exactos de furni y barra rápida | — (complementario) |
| Robosort | ordenar pilas wired | interop → `:sort` / `:sort all` |
| furni-price | precio del furni clicado (mercado/tienda/NFT) | precios por conversación y "bajo el puntero" |
| market-watch | alertas de precio | — (no se pisa) |
| trade-calculator | valor de un trade | — |
| trax-machine | editor de canciones Trax | — |
| macros | grabar/repetir clics | — |
| energy-saver | capar FPS | — |
| hplus | ajustes QoL (looks, filtros, hotkeys, room view, órdenes, quests, Mpu, totalizadores) | — |
| message-logger | registrar/buscar chat | — |
| word-alert | avisos por palabras | — |
| easy-interaction | clicar comandos/enlaces en el chat | — |
| friend-folders | carpetas del friend bar | — |

→ De la lista anterior, Agent **no roba nada**. Su territorio es la capa conversacional/de IA y las capacidades de diseño, análisis y conocimiento que los demás no cubren.

---

## 3. Rol de Agent (diferenciador)

Agent = tu copiloto de IA en el chat. Combina:
- lo que **solo él sabe hacer** (diseño generativo, wired, suelo, explicaciones, resúmenes, planes multi-paso);
- lo que **le delega** a otro plugin cuando el usuario pide algo que ese plugin ya hace, vía interop (§7) o, antes de que exista, vía comando copiable.

---

## 4. Catálogo de capacidades PROPIAS de Agent (a implementar/ya hecho)

Estado: ✅ ya hecho · 🟡 diseñado/parcial · ⬜ planificado.

### A. Conversación (base)
- Memoria de la conversación (últimos N turnos), ediciones de seguimiento, "sube todo 2 bloques", "mueve el sofá", "quita lo que rompe el estilo". ✅
- 9 idiomas; respuestas en el idioma del jugador. ✅
- Bot animado 4 formas × 8 colores, sin imagen. ✅
- Comandos `:agent` y `:agent-ask <texto>`. ✅

### B. Diseño de salas
- Propuesta de `furni` con `code,x,y,z,rotation,state`, validación contra room+inventario+BC. ✅
- Blueprints azules en la sala (opción de ocultar la sala detrás). ✅
- Export G-Presets al portapapeles y a archivo (`"save":"nombre.json"` → `agent.data/nombre.json`). ✅
- Alturas `z`, puerta, caminos libres, estilos/colores coherentes. ✅
- ⬜ Proponer **variantes** de un diseño (2-3 opciones) con botones: "otra idea".
- ⬜ Estimación de piezas que faltan en inventario (qué comprar/BC) para construir el plan.

### C. Wired
- Diseño de wired: 35 clases soportadas (triggers/condiciones/efectos/selectores/extras/variables), validación y export G-Presets. ✅
- Resumen de plan: piezas / cajas wired / variables. ✅
- 🟡 Leer el wired de la sala (cuando haya derechos): `Wired.ask_variables()`, `Wired.ask_values()`, `Wired.can_edit()`, eventos `wired_variables`/`wired_values`; "esta sala tiene X triggers, Y condiciones, y hace…". (permiso `wired`)
- ⬜ Plantillas verificadas para juegos: capturar presets reales (demo y, con permiso, una sala de pruebas en habbo.com.br) → 3 en raya, "hola al entrar", contador, puerta con botón.
- ⬜ Señales (send_signal/recv_signal) cuando se capture una plantilla que las valide; hoy "solo plantilla".

### D. Suelo (floor)
- Propuesta `floor.rows` + puerta + dirección; vista previa gráfica de alturas; botones Abrir editor → Previsualizar → Guardar/Descartar. ✅
- ⬜ Comandos de suelo: "plano 10×14", "piscina en medio", "dos niveles", "pasillo", validados con `FloorEditor.taken()` (tiles con furni no se tocan).

### E. Mercado y precios
- Precio de un furni: media, mínimo, nº ofertas, historial de días. ✅ (tarjeta + tabla + gráfico)
- "¿Cuánto vale esto?" usando el furni bajo el puntero (`Pointer.tile()`). ✅
- "¿Dónde lo consigo?" → botón que llama `Shop.open_furni(code)`. ⬜ (campo `"shop":"<code>"`)
- "¿Cuánto vale mi sala?" → suma de medias de los furnis de la sala (con límite y caché). ⬜
- Búsqueda de ofertas (`Market.ask`) y frase: "la más barata de X es…". ⬜
- 🟡 Vender/reformar: solo con §8 (API + permiso + confirmación). ANTES, solo lectura.

### F. Conocimiento (furni, sala, hotel)
- Describir la sala: nombre, dueño, tags, tamaño, puerta, cuántas piezas por categoría. 🟡
- "¿Qué es este furni?" / "¿de qué colección es?" → nombre + categoría desde gamedata (ya en snapshot) + explicación del modelo solo si lo sabe seguro.
- "Historia del furni" → **dataset curado y citado** (`furni.md`: item, origen, rareza, campaña/año, fuente). Nunca inventar; si no está, decirlo. ⬜
- "¿Cómo se consigue?" → tienda (`Shop.open_furni`) si está en catálogo, BC si es prestado, mercado si hay ofertas. 🟡

### G. Sala / entorno (insights)
- Estado: tamaño, puerta, tags, si es tuya / derechos (`Room.info()`). ✅ parcial
- ⬜ "¿Puedo editar el wired aquí?" (`Wired.can_edit()`), "¿puedo construir?" (`Room.can_build()`).
- ⬜ Caminabilidad: usar `Room.way()` para avisar si un mueble bloquea la puerta o un camino.
- ⬜ "¿Qué mascotas/bots hay?" (`Room.pets()`/`Room.bots()`).

### H. Inventario
- "¿Qué puedo montar con lo que tengo?" → el modelo razona con el snapshot de inventario. 🟡
- ⬜ "Busca X en mi inventario" (subconjunto por nombre/categoría/color).
- ⬜ "Furnis duplicados / que no uso" (agrupación por código y conteo).
- ⬜ Sugerencia de presets a partir del inventario (coherencia de estilo).

### I. Cartera (opcional, off por defecto)
- ⬜ Con permiso `purse`: "¿cuántos créditos/diamantes tengo?". Solo lectura, nunca gastar. Toggle "Incluir mi cartera" (off).

### J. Chat / widgets (UX tipo bots.plainconcepts.com)
- Burbujas de conversación, chips de sugerencias, tarjetas, métricas (grid), tabla ordenable, gráfico de ventas, vista previa de suelo, botones de estado. ✅
- ⬜ Tarjeta de "plan" plegable con lista de piezas agrupada.
- ⬜ Botones inline por acción sugerida (Copiar comando / Abrir tienda / Aplicar suelo / Guardar / Otra idea).
- ⬜ "thinking" con pasos visibles ("Leyendo la sala…", "Consultando precios…").

### K. Seguridad y privacidad
- Lista explícita de lo que va a OpenCode (mensaje + sala + inventario/BC + puntero + suelo), declarada en `web.does`. ✅
- Sin `speak`; sin guardar datos reales en commits/tests (demo + valores inventados). ✅

---

## 5. Mapa de permisos del plugin (objetivo)

| Permiso | Para | Estado |
|---|---|---|
| web | OpenCode (chat de diseño) | ✅ |
| inventory | ver qué tienes | ✅ |
| clipboard | Copiar preset / Copiar comando | ✅ |
| shop | precios, "dónde conseguirlo" | ✅ |
| floor | cambiar suelo (con clic) | ✅ |
| wired | leer wired de la sala (futuro) | 🟡 |
| read_clipboard | pegar presets (futuro) | 🟡 |
| purse | ver cartera (toggle off) | ⬜ |
| plugins | interop (solo si upstream la acepta) | ⬜ (§7) |
| market_offer | vender/reformar (solo con §8) | ⬜ (§8) |
| automation | repetir acciones sin ti (solo si se pide) | ⬜ |
| **speak** | 🚫 **nunca** | — |

---

## 6. Roadmap de implementación (F0–F10) con criterios de hecho

### F0 — Rename a Agent ✅ HECHO
DoD: `cargo plugin check` verde, `:agent`/`:agent-ask`, textos 9 idiomas, PR renombrada.

### F1 — Mapa del ecosistema ✅ HECHO
Skills por plugin, `docs/plugins-commands.md`, `src/plugins.md`.

### F2 — Consumir el mapa sin interop ✅ HECHO
Tarjeta "comando sugerido" + Copiar comando. Sin ejecutar.

### F3 — Capacidades propias: mercado + suelo + diseño ✅ HECHO
Mercado (media/mín/ofertas/días, gráfico, tabla, puntero), suelo (preview+confirmar), wired, export/guardar JSON.

### F4 — Insights de sala e inventario ✅ HECHO
Describir sala, sugerencias de inventario, dónde conseguirlo (`Shop.open_furni`), "cuánto vale mi sala".
DoD: demo: "¿dónde consigo el Dragón?" abre el catálogo; "¿qué puedo montar con mi inventario?" da un plan. Implementado: `shop` + botón Open in shop, `room_value` + tarjeta de valoración con tabla, guías de inventario/sala.

### F5 — Skills y datasets de conocimiento 🟡 EN CURSO (skills de diseño/muebles/mercado/wired + evals hechos; falta dataset histórico citado)
`furni.md` curado (iconos de Habbo, raros, campañas) con fuente por ficha; se incluye en el prompt.
DoD: "historia del Dragón" responde solo si está en el dataset; si no, lo dice y sugiere tienda/mercado.

### F6 — Plantillas wired verificadas ⬜
Capturar 3-8 presets reales con wired en `src/templates` y pocos shots; validar en demo y (con permiso) en salas de prueba de habbo.com.br.
DoD: "hazme un 3 en raya funcional" genera un preset que Ezbuilder/Presets construye y juega.

### F7 — Interop (PROPUESTA a upstream) ⬜ VER §7 (no bloquea; Agent funciona sin ella).

### F8 — Mercadillo seguro (depende de §8) ⬜
Vender/reformar con confirmación. Hasta entonces, solo lectura.

### F9 — Polaco y widgets ⬜
Variantes de diseño, pasos de "thinking", tarjetas de plan agrupadas, botones inline.

### F10 — Publicación ⬜
`news` en/es, changelog, capturas reales, PR #33 fuera de draft, shop page.

---

## 7. PROPUESTA de API de intercomunicación (opt-in, a upstream)

**Repositorio destino**: `michyaraque/rustbbo` (el cliente). PR aparte de la del plugin.

### 7.1 Principio
Un plugin **solo recibe o es invocado si lo acepta explícitamente**. Si no declara nada, es invisible e inalcanzable. Los plugins existentes no cambian de comportamiento.

### 7.2 Consentimiento en `Cargo.toml`

    [package.metadata.plugin.communication]
    invoke = ["sort", "sort all"]      # comandos propios que deja ejecutar a otros
    posts = ["room.changed", "market.*"] # topics que escucha

- Sin sección → acepta nada (opt-in).
- Comandos por nombre (sin `:`), minúsculas; `*` = todos (no recomendado).
- Topics [a-z0-9_.] con `*` como sufijo; el catálogo/tienda muestra "se comunica con otros plugins" antes de instalar.

### 7.3 Área `Plugins`

    pub struct PluginInfo {
        pub id: String, pub name: String, pub version: String, pub author: String,
        pub commands: Vec<String>, pub windows: Vec<String>,
    }

    pub trait PluginsHost {
        fn installed(&mut self) -> Vec<PluginInfo>;                       // sin secretos
        #[needs(Plugins)] fn invoke(&mut self, plugin: &str, command: &str, words: &str) -> bool;
        #[needs(Plugins)] fn open(&mut self, plugin: &str, window: &str) -> bool;
        #[needs(Plugins)] fn post(&mut self, topic: &str, payload: &str);
    }

    pub struct PluginMessage { pub from: String, pub topic: String, pub payload: String }

- `invoke`: ejecuta la acción `Command` del destino como si el jugador tecleara `:command words`, **sin pasar por el chat del servidor**; los permisos del destino se siguen aplicando; el emisor no hereda nada.
- `open`: abre la ventana (Place::Window) del destino solo si está en su lista pública; el jugador la ve.
- `post`: mensaje topic+payload (payload ≤ 4 KB, JSON recomendado); solo lo reciben los suscritos.

### 7.4 Permiso y seguridad
- Permiso `plugins = "plugins"` ("ver y dirigir otros plugins en tu nombre, y hablar con ellos").
- `invoke`/`post` desde un temporizador/autómata requieren además `automation`.
- Protección de bucles: re-invocación ≤ 4 niveles y ≤ 20 por frame y plugin; exceso → `false` + log.
- Un plugin no puede forzar a otro a hablar (`speak`) ni a gastar; las puertas del destino siguen cerrando.

### 7.5 Cambios en el cliente (solo Rustbbo, no el plugin)
1. `crates/plugins/src/api/plugins.rs` + exponer en `api/mod.rs`; añadir al final de `areas!`.
2. `permission.rs`: `Plugins = "plugins"`; regenerar `needs.rs`, docs y catálogo.
3. `crates/plugins/src/events`: `PluginMessage` + `EventKind::PluginMessage`.
4. `host/event.rs`: `Event::PluginInvoke/PluginOpen/PluginPost`; el módulo `client_plugins` resuelve contra `self.running` usando el `communication` del destino.
5. `client_plugins/desk/plugins.rs`: implementa `PluginsHost`.
6. `plugins::testing`: simular `installed/invoke/post` y tests.
7. Bump `ADDITIONS` 13 → 14; actualizar `tests/format.rs` y docs.
8. Abrir PR a `michyaraque/rustbbo` con tests; enlazar desde la PR #33.

### 7.6 Plan B (si no aceptan la PR)
- Agent sigue funcionando: comando copiable, export/guardar JSON, diseño, wired, suelo, mercado. Nada depende de la interop.
- Si la aceptan, se enciende el botón "Ejecutar" y Agent llama `Plugins.invoke`.

---

## 8. PROPUESTA de mercadillo seguro (opt-in, a upstream)

Ver `docs/market-offers-api.md`: `Market.ask_own_offers()` + `market_own_offers`, `Market.list/cancel/relist` con permiso `market_offer` y guarda "solo tras clic". Agent muestra "[Vender por N] / [Cancelar]" → confirmación → llama la API. Sin API: solo lectura. Sin `packets`.

---

## 9. Cómo probarlo todo

- Plugin: `cargo plugin check` (hoy 23 tests); un test por fase.
- Demo headless: `rustbbo.exe --demo --plugins C:\Projects\Rustbbo\plugins --snapshot` (UI, chat, suelo, wired, mercado).
- Live (solo con permiso): habbo.com.br, salas propias, wired reales y mercado real; nunca datos reales en commits.
- Interop: en Rustbbo, tests de `PluginsHost` con dos plugins simulados (uno invoca, otro acepta/no acepta); `cargo test` del workspace.

---

## 10. PROPUESTA de modelos locales y Claude Code (-p) (a upstream)

Ver `docs/local-model-api.md`: el permiso `web` de Rustbbo hoy es solo `https` a hosts públicos y rechaza `localhost`; los plugins no pueden lanzar programas. Propuesta: una lista `local = ["http://localhost:11434", ...]` solo para loopback con puerto explícito (bloque propio y legible en la página del plugin) y, para `claude -p`, un puente local (`tools/local_bridge.mjs`) que expone `/v1/models` y `/v1/chat/completions` envolviendo `claude -p`; Ollama/LM Studio/llama.cpp ya hablan esa API. Al llegar, Agent añade ajuste **Source**: OpenCode Go / OpenCode Pay as you go / Local endpoint (URL + clave opcional + modelos).

---

## 11. Definición de hecho final

Agent publicado en la tienda con diseño + wired + suelo + mercado lectura + insights + conocimiento citado + widgets; sin `speak`; interop ROPUESTA a upstream y funcionando igual si no llega. PR #33 fuera de draft con capturas reales y `news` en/es.