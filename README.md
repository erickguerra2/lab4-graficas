# 🚀 Spacecraft Renderer (Raylib + CPU Rasterizer)

Este proyecto renderiza un **modelo 3D en formato `.obj`** con un **skybox espacial** y **sombreado suave tipo Gouraud**, implementado completamente en **CPU** y mostrado usando **Raylib**.

---

## 🎮 Controles

| Tecla | Acción |
|-------|--------|
| **A / D** | Rotar cámara horizontalmente alrededor de la nave |
| **W / S** | Rotar cámara verticalmente |
| **P** | Tomar una captura (`render.png`) del frame actual |

---

## ☀️ Iluminación

El sistema de iluminación simula **luz solar fija**, cálida y anaranjada, afectando la nave con **sombreado metálico realista**.  
Las sombras y brillos cambian dinámicamente al mover la cámara.

---

## 🌌 Skybox

El fondo utiliza un **skybox cúbico** cargado desde las imágenes dentro de:
assets/sky/
---

## 📸 Capturas

Al presionar la tecla **P**, se guarda automáticamente una imagen `render.png` en el directorio raíz del proyecto.

Ejemplo de resultado:

![Render Ejemplo](render.png)

