#![cfg(target_os = "windows")]

use std::mem;
use std::time::Duration;

use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, PM_REMOVE, WM_PAINT,
};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::pump_events::EventLoopExtPumpEvents;
use winit::platform::windows::EventLoopBuilderExtWindows;
use winit::window::{Window, WindowId};

#[derive(Default)]
struct ModalRedraw {
    window: Option<Window>,
    redraws: usize,
}

fn dispatch_paint(window: &Window) -> bool {
    let hwnd = u64::from(window.id()) as isize;
    unsafe {
        let mut message = mem::zeroed();
        if PeekMessageW(&mut message, hwnd, WM_PAINT, WM_PAINT, PM_REMOVE) == 0 {
            return false;
        }
        DispatchMessageW(&message);
    }
    true
}

impl ApplicationHandler for ModalRedraw {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_active(false)
            .with_decorations(false)
            .with_inner_size(PhysicalSize::new(1, 1));
        let window = event_loop.create_window(attributes).unwrap();
        for _ in 0..2 {
            window.request_redraw();
            assert!(dispatch_paint(&window));
            assert!(!dispatch_paint(&window), "nested WM_PAINT queued itself again");
        }
        self.window = Some(window);
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let WindowEvent::RedrawRequested = event {
            self.redraws += 1;
            if self.redraws == 1 {
                self.window.as_ref().unwrap().request_redraw();
            }
        }
    }
}

#[test]
fn nested_paint_waits_for_callback_and_preserves_next_frame() {
    let mut event_loop = EventLoop::builder().with_any_thread(true).build().unwrap();
    let mut app = ModalRedraw::default();
    for _ in 0..4 {
        event_loop.pump_app_events(Some(Duration::ZERO), &mut app);
    }
    assert!(app.redraws >= 2);
}
