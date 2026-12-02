//! Tarjeta que recomienda instalar una versión nueva (solo en escritorio).

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::actualizacion::{self, Actualizacion};
use crate::estado::Global;
use crate::iconos::Icono;

#[component]
pub fn AvisoActualizacion() -> impl IntoView {
    let app = expect_context::<Global>();
    let nueva = RwSignal::new(None::<Actualizacion>);
    spawn_local(async move { nueva.set(actualizacion::buscar().await) });

    let descargar = move |_| {
        let Some(a) = nueva.get_untracked() else { return };
        spawn_local(async move {
            if let Err(e) = actualizacion::descargar(&a).await {
                app.error.set(Some(format!("No se pudo abrir la página de descarga: {e}")));
            }
        });
    };
    let omitir = move |_| {
        if let Some(a) = nueva.get_untracked() {
            actualizacion::omitir(&a.version);
        }
        nueva.set(None);
    };

    move || {
        nueva.get().map(|a| {
            view! {
                <aside class="actualizacion" role="status" aria-live="polite">
                    <span class="actualizacion-icono">
                        <Icono nombre="exportar" tam=18 />
                    </span>
                    <div class="actualizacion-texto">
                        <strong>{format!("Nojalo {} ya está disponible", a.version)}</strong>
                        <span>
                            {format!(
                                "Tienes la {}. Descarga el instalador e instálalo encima: tus cursos se conservan.",
                                a.instalada,
                            )}
                        </span>
                        <div class="actualizacion-botones">
                            <button class="primario" on:click=descargar>
                                "Descargar"
                            </button>
                            <button on:click=move |_| nueva.set(None)>"Ahora no"</button>
                            <button class="sutil" on:click=omitir>
                                "Omitir esta versión"
                            </button>
                        </div>
                    </div>
                </aside>
            }
        })
    }
}
