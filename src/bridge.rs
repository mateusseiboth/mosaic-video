//! `VideoLibrary` QML element: the collection as JSON (thumbnails and
//! lengths filled in on a worker thread) and the file given on the command
//! line, if any.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, items_json)]
        /// `file://` URL passed as an argument (e.g. by Photos), or "".
        #[qproperty(QString, start_file)]
        type VideoLibrary = super::VideoLibraryRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut VideoLibrary>);
    }

    impl cxx_qt::Threading for VideoLibrary {}
    impl cxx_qt::Initialize for VideoLibrary {}

    #[auto_cxx_name]
    extern "RustQt" {
        /// Legendas de um arquivo .srt/.vtt ao lado do vídeo.
        #[qobject]
        #[qml_element]
        #[qproperty(bool, has_file)]
        type Captions = super::CaptionsRust;

        /// Lê a legenda do vídeo em `url` (file://…).
        #[qinvokable]
        fn load(self: Pin<&mut Captions>, url: &QString);
        /// O texto na tela em `ms` ("" entre as falas).
        #[qinvokable]
        fn text_at(self: &Captions, ms: i64) -> QString;
    }
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::captions::{self, Cue};
use crate::library::{self, Video};

#[derive(Default)]
pub struct CaptionsRust {
    has_file: bool,
    cues: Vec<Cue>,
}

impl qobject::Captions {
    fn load(mut self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        let path = url.strip_prefix("file://").unwrap_or(&url);
        let cues = captions::load_for(std::path::Path::new(path));
        let has_file = !cues.is_empty();
        self.as_mut().rust_mut().cues = cues;
        self.as_mut().set_has_file(has_file);
    }

    fn text_at(&self, ms: i64) -> QString {
        QString::from(captions::text_at(&self.cues, ms))
    }
}

#[derive(Default)]
pub struct VideoLibraryRust {
    items_json: QString,
    start_file: QString,
    items: Vec<Video>,
    generation: u64,
}

impl cxx_qt::Initialize for qobject::VideoLibrary {
    fn initialize(mut self: Pin<&mut Self>) {
        if library::demo() {
            library::make_demo();
        }
        let arg = std::env::args().skip(1).find(|a| !a.starts_with("--"));
        if let Some(a) = arg {
            let path = std::fs::canonicalize(&a).map(|p| p.to_string_lossy().into_owned()).unwrap_or(a);
            let url = if path.contains("://") { path } else { format!("file://{path}") };
            self.as_mut().set_start_file(QString::from(&url));
        }
        self.refresh();
    }
}

impl qobject::VideoLibrary {
    fn publish(mut self: Pin<&mut Self>) {
        let json = serde_json::to_string(&self.items).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_items_json(QString::from(&json));
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let items = library::scan();
        let work = items.clone();
        let generation = {
            let mut r = self.as_mut().rust_mut();
            r.items = items;
            r.generation += 1;
            r.generation
        };
        self.as_mut().publish();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            for v in work {
                let duration = library::duration(&v.path);
                let thumb = if v.thumb.is_empty() { library::make_thumb(&v).unwrap_or_default() } else { v.thumb.clone() };
                let path = v.path.clone();
                if qt.queue(move |o| o.update(generation, path, duration, thumb)).is_err() {
                    return;
                }
            }
        });
    }

    fn update(mut self: Pin<&mut Self>, generation: u64, path: String, duration: i64, thumb: String) {
        if generation != self.generation {
            return;
        }
        if let Some(v) = self.as_mut().rust_mut().items.iter_mut().find(|v| v.path == path) {
            v.duration = duration;
            v.thumb = thumb;
        }
        self.publish();
    }
}
