# AGENT — plan detallado (v2)

## Decisiones cerradas
1. Nombre: **Agent** (rename de Aideas).
2. Sin API de interop todavía -> trabajamos con lo que hay: **skills por plugin + registro de comandos**. La API Plugs queda como propuesta (F3).
3. Nunca enviar mensajes de chat (speak prohibido), ni hablar con gente.
4. Confirmaciones dentro del chat, con botones (el clic en la ventana de Agent vale como gesto del jugador).
5. Mercadillo: vender/reformar solo con confirmacion previa (permiso dedicado mas adelante).

## Realidad tecnica (investigacion)
- No hay area Plugins en la API de plugins de Rustbbo. Los plugins no se invocan entre si hoy: un :comando solo lo dispara el jugador tecleandolo. Windows.show() solo toca ventanas propias.
- FloorEditor disponible (plan/set_plan/save, permiso floor), limitado a guardar justo tras un clic en la ventana del plugin.
- Market permite leer (precios, ofertas, busquedas) pero prohibe vender/comprar. Vender = MakeOffer/CancelMarketplaceOffer; solo via packets o permiso dedicado nuevo. Confirmacion obligatoria.
- 16 plugins en rustbbo-plugins: agent, buildkit, easy-build, easy-interaction, energy-saver, friend-folders, furni-price, hplus, macros, market-watch, message-logger, presets, robosort, trade-calculator, trax-machine, word-alert.

## Fases

### F0 — Rename a Agent
Carpeta plugins/agent, package agent, :agent + :agent-ask, textos (9 idiomas), README, struct Agent, lock regenerado. DoD: cargo plugin check verde, PR #33 renombrada.

### F1 — Mapa del ecosistema
- .agents/skills/plugins/<nombre>/SKILL.md por plugin: que hace, carpeta, comandos y argumentos, ventanas/botones, permisos, ficheros clave.
- plugins/agent/src/plugins.md: catalogo compacto inyectado en el prompt de Agent.
- docs/plugins-commands.md: registro canonico para humanos.

### F2 — Consumir el mapa
- Prompt de Agent: si lo que pide el usuario ya lo hace otro plugin, devolver la orden + comando.
- Botones/chips en el chat: [Abrir Presets], [Copiar :sort all], etc.

### F3 — API de interop (Rustbbo)
- docs/plugins-interop-api.md: area Plugins (installed/invoke/open/post + evento plugin_message), permiso plugins, gated por automation y los permisos del destino, bump ADDITIONS.
- PR a upstream michyaraque/rustbbo.

### F4 — Capacidades propias de Agent
- Floor: FloorEditor.set_plan() + save() (permiso floor).
- Precio de lo que ves: Pointer.target()/tile() + Market.ask_prices (permiso shop).
- Describir la sala: Furniture.all(), Room.info()/tiles(), Inventory.kinds().
- Presets G-Presets + wired (ya hechos).

### F5 — Mercadillo seguro
- Market.own_offers()/list()/relist()/cancel() + permiso market_offer + confirmacion con boton.

### F6 — Pulido y publicacion
Permisos declarados y verificados (el jugador los lee en rojo), news en/es, changelog, capturas reales, PR.

## Matriz de permisos
| Fase | Permisos nuevos | Notas |
|---|---|---|
| hoy | web, inventory, clipboard, shop | IA + inventario + preset + precios |
| F4 | read_clipboard, floor | pegar presets, suelo |
| F2/F3 | plugins (+automation) | hub (cuando exista la API) |
| F5 | market_offer | vender con confirmacion |
| jamas | speak | no habla |

## Repos implicados
- rustbbo-plugins (fork + PR): el plugin Agent + skills + registros.
- rustbbo (cliente): solo la API de interop (F3) y mercadillo (F5), como PR a upstream.

## Orden de ejecucion
1. Terminar cargo plugin check del rename.
2. F1: skills por plugin + plugins.md + docs/plugins-commands.md.
3. Commit/PR del rename + F1, migrar instalacion local (agent.plugin + key/settings).
4. F3: docs/plugins-interop-api.md.


## Estado de ejecucion

- F0 rename a Agent: hecho en el plugin (package, comandos, textos, README, skills).
- F1 skills por plugin + registro de comandos: hecho (.agents/skills/plugin-*, docs/plugins-commands.md, src/plugins.md).
- F2 consumir el mapa: hecho en el chat (tarjeta de comando sugerido con boton Copiar comando); ejecutar requiere F3.
- F3 API de interop: disenada en docs/plugins-interop-api.md; pendiente de implementar en el repo Rustbbo.
- F4 capacidades propias: hecho floor con vista previa y botones (confirmar/guardar), precio bajo el puntero, tarjeta de mercado con tabla y grafico, resumen de plan/wired.
- F5 mercadillo seguro: disenado en docs/market-offers-api.md; pendiente de API en Rustbbo; el plugin ya muestra precios.
- F6 pulido y publicacion: README, capturas pendientes, PR #33 en borrador.
- UI: chat renovado con tarjetas, metricas, tabla, grafico de ventas, vista previa de suelo, chips y botones.
