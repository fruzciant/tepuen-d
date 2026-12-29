# Puentes · Simulador Sísmico Nativo

Reconstrucción nativa en **Rust + `iced` (GPU `wgpu` / fallback `tiny-skia`)** del simulador de propagación sísmica y disipación de energía mecánica en puentes atirantados, diseñada para **Linux, macOS y Windows** sin navegador ni WebView embebido.

## Arquitectura

- **`crates/puentes-core`**: motor físico puro (sin GUI) y pruebas unitarias.
  - Propagación de ondas de cuerpo (P y S), escalamiento de magnitud Brune (1970) y modelo de 8 capas terrestres con zona de sombra de ondas S en el núcleo externo líquido.
  - Tipos de suelo (Roca, Arcilla, Arena), amplificación de sitio y ondas superficiales Love y Rayleigh.
  - Integrador Runge-Kutta de 4.º orden (RK4) con sub-pasos fijos ($\Delta t \le 2\text{ ms}$) para estabilidad numérica en tiempo real, ondícula de Ricker, modos **Sin control**, **TMD** y **NS-TMD** (rigidez negativa) con verificación analítica de estabilidad $\alpha > -1/(1+\mu\gamma^2)$.
  - Grabador de estudios experimentales (36 variables en 6 grupos) y exportación nativa a **Excel (`.xlsx`, 3 hojas)** y **CSV (`.csv`)**.
- **`crates/puentes-app`**: aplicación de escritorio nativa acelerada por GPU con dos temas intercambiables (**Claro técnico** y **Oscuro de laboratorio**) y 4 vistas especializadas:
  1. **Puente y NS-TMD**: animación del puente atirantado accionada por RK4, sismógrafo multicanal en vivo, sintonización SDOF/TMD/NS-TMD y esquema mecánico.
  2. **Ondas P/S y Tierra**: onda viajera $u(x,t)$, oscilación $u(0,t)$, curvas $v(\rho)$ y $T(f)$, diagrama de fase, energía y corte geológico interactivo 2D.
  3. **Suelos: Love y Rayleigh**: perfil de suelo 2D con puente, ondas Love y Rayleigh (con órbitas elípticas retrógradas), comparativa de amplitudes y tabla completa.
  4. **Comparativa y Exportar**: superposición determinista de 12 s (Sin control vs TMD vs NS-TMD), registro de pruebas y exportación directa `.xlsx` / `.csv`.

## Compilación y ejecución

```bash
# Ejecutar en modo optimizado (recomendado para 60–120 FPS)
cargo run --release -p puentes-app

# Ejecutar pruebas del motor físico y exportador
cargo test --workspace
```

### Compilación para Linux, macOS y Windows

- **Linux**: `cargo build --release -p puentes-app` → `target/release/puentes`
- **macOS (Apple Silicon / Intel)**: `cargo build --release -p puentes-app` → `target/release/puentes`
- **Windows**: `cargo build --release -p puentes-app` → `target/release/puentes.exe`
- También se incluye [`.github/workflows/build.yml`](.github/workflows/build.yml) para compilar automáticamente binarios nativos en los 3 sistemas operativos.
