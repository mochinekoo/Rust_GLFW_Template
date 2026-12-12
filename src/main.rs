mod mochineko_engine;
pub mod shader_manager;
pub mod triangle;

use std::ffi::CString;
use std::fs;
use glfw::{Action, Context, Key};
use mochineko_engine::MochinekoEngine;
use rfd::{MessageButtons, MessageDialog, MessageLevel};
use crate::triangle::Triangle;

fn main() {
    let mut engine = MochinekoEngine::new();

    unsafe {
        if !engine.init() {
            MessageDialog::new()
                .set_level(MessageLevel::Error)
                .set_title("エラー")
                .set_description("エンジンの初期化に失敗しました")
                .set_buttons(MessageButtons::Ok)
                .show();
            return;
        }
    }

    let (window, events, shader_manager, glfw) = engine.get();

    unsafe { gl::Viewport(0, 0, 1280, 720); }
    let mut triangle = Triangle::new();
    triangle.init();
    
    unsafe {
        while !window.should_close() {
            glfw.poll_events();

            for (_, event) in glfw::flush_messages(&events) {
                match event {
                    glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                        window.set_should_close(true);
                    }
                    _ => {}
                }
            }

            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);

            gl::UseProgram(shader_manager.get_shader_program());
            triangle.update();
            triangle.draw();

            window.swap_buffers();
        }
    }


}
