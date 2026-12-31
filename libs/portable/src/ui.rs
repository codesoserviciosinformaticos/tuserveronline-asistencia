// Aviso «Cargando…» de TuServerOnline: tres tiras apiladas (logo, círculo animado y texto).
use native_windows_gui as nwg;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const LOGO_DATA: &[u8] = include_bytes!("./res/logo.png");
const GIF_DATA: &[u8] = include_bytes!("./res/spin.gif");
const LABEL_DATA: &[u8] = include_bytes!("./res/label.png");
const WIDTH: i32 = 360;
const LOGO_HEIGHT: i32 = 104;
const GIF_HEIGHT: i32 = 40;
const LABEL_HEIGHT: i32 = 62;
const GIF_DELAY: u64 = 40;
const BG_COLOR: [u8; 3] = [255, 255, 255];

fn strip(
    parent: &nwg::Window,
    bitmap: &nwg::Bitmap,
    y: i32,
    height: i32,
) -> Result<nwg::ImageFrame, nwg::NwgError> {
    let mut frame = Default::default();
    nwg::ImageFrame::builder()
        .parent(parent)
        .position((0, y))
        .size((WIDTH, height))
        .background_color(Some(BG_COLOR))
        .bitmap(Some(bitmap))
        .build(&mut frame)?;
    Ok(frame)
}

fn ui() -> Result<(), nwg::NwgError> {
    nwg::init()?;

    let decoder = nwg::ImageDecoder::new()?;
    let source = decoder.from_stream(GIF_DATA)?;
    let mut frames = Vec::new();
    for index in 0..source.frame_count() {
        frames.push(source.frame(index)?.as_bitmap()?);
    }
    if frames.is_empty() {
        return Err(nwg::NwgError::ImageDecoderError(
            -1,
            "no gif images".to_string(),
        ));
    }
    let logo = nwg::Bitmap::from_bin(LOGO_DATA)?;
    let label = nwg::Bitmap::from_bin(LABEL_DATA)?;

    let mut window = nwg::Window::default();
    nwg::Window::builder()
        .title("TuServerOnline")
        .flags(nwg::WindowFlags::POPUP)
        .size((WIDTH, LOGO_HEIGHT + GIF_HEIGHT + LABEL_HEIGHT))
        .center(true)
        .build(&mut window)?;
    let _logo = strip(&window, &logo, 0, LOGO_HEIGHT)?;
    let spinner = strip(&window, &frames[0], LOGO_HEIGHT, GIF_HEIGHT)?;
    let _label = strip(&window, &label, LOGO_HEIGHT + GIF_HEIGHT, LABEL_HEIGHT)?;

    let mut timer = nwg::AnimationTimer::default();
    nwg::AnimationTimer::builder()
        .parent(&window)
        .interval(std::time::Duration::from_millis(GIF_DELAY))
        .build(&mut timer)?;

    let handle = window.handle;
    let state = Rc::new((spinner, RefCell::new(frames), Cell::new(0usize)));
    let events = state.clone();
    let handler = nwg::full_bind_event_handler(&handle, move |event, _data, _handle| match event {
        nwg::Event::OnWindowClose => nwg::stop_thread_dispatch(),
        nwg::Event::OnTimerTick => {
            let (spinner, frames, index) = &*events;
            let frames = frames.borrow();
            index.set((index.get() + 1) % frames.len());
            spinner.set_bitmap(Some(&frames[index.get()]));
        }
        _ => {}
    });

    window.set_visible(true);
    timer.start();
    nwg::dispatch_thread_events();
    nwg::unbind_event_handler(&handler);
    Ok(())
}

// La ventana desaparece al terminar el proceso.
pub fn setup() {
    std::thread::spawn(move || {
        if let Err(e) = ui() {
            eprintln!("{:?}", e);
        }
    });
}
