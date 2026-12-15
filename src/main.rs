mod mochineko_engine;
pub mod shader_manager;
pub mod triangle;
pub mod object_manager;

use std::cell::RefCell;
use std::ffi::CString;
use std::fs;
use std::sync::LazyLock;
use glfw::{Action, Context, Key};
use mochineko_engine::MochinekoEngine;
use rfd::{MessageButtons, MessageDialog, MessageLevel};
use crate::mochineko_engine::ENGINE_INSTANCE;
use crate::triangle::Triangle;

fn main() {
    unsafe {
        ENGINE_INSTANCE = Box::into_raw(Box::new(MochinekoEngine::new()));
        let mut engine = ENGINE_INSTANCE.as_mut().unwrap();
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

        let (window, events, shader_manager, glfw, obj_manager) = engine.get();

        unsafe { gl::Viewport(0, 0, 1280, 720); }
        obj_manager.add_obj(Triangle::new());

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
                obj_manager.update_obj();
                obj_manager.draw_obj();

                window.swap_buffers();
            }
        }
    }

}
