# rex-monitor (prototipo para REX)

Monitoreo de CPU, RAM, GPU, memoria de GPU, temperaturas y batería **sin permisos de administrador**.

- CPU/RAM: `sysinfo` 0.40 (MIT). GPU: contadores PDH de Windows (`GPU Engine`, `GPU Adapter Memory`), los mismos del Administrador de tareas; funcionan en AMD, NVIDIA e Intel.
- Temperaturas: lo que Windows exponga. En portátiles AMD suele venir vacío; ahí la temperatura de la GPU/APU se lee con **ADLX** (siguiente paso).
- Estado: las pruebas pasan en Linux y `cargo clippy --target x86_64-pc-windows-gnu` queda sin avisos. **Todavía no se ejecutó en Windows.**

## Probar en Windows
```
cd rex-monitor
cargo run --example monitor            # todo el sistema
cargo run --example monitor -- 1234    # y además el proceso con PID 1234
```
Debe imprimir una línea JSON por segundo. `gpu_percent` debería parecerse al del Administrador de tareas (pestaña Rendimiento → GPU).

## Integrar en Tauri
- `integracion/tauri_monitor.rs`: hilo que emite `rex://monitor` cada segundo, y los comandos `monitor_set_game` y `monitor_stop`.
- `integracion/monitor_widget.html`: 4 tarjetas con gráfico, que usan las variables del tema. Si lo abres directo en el navegador, muestra datos simulados.

## Siguientes piezas (ver el informe, sección 6.8)
1. ADLX (AMD): temperatura, reloj y consumo de la GPU, más los ajustes RSR, AFMF y Chill.
2. NVML (NVIDIA) con `nvml-wrapper`.
3. FPS y tiempos de frame con PresentMon (MIT) como programa externo.
4. Temperatura del CPU opcional con LibreHardwareMonitor + PawnIO (pide administrador).
