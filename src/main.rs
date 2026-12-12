mod mochineko_engine;
pub mod shader_manager;

use std::ffi::CString;
use std::fs;
use glfw::{Action, Context, Key};
use mochineko_engine::MochinekoEngine;
use rfd::{MessageButtons, MessageDialog, MessageLevel};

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
    let vertices: [f32; 9] = [
        0.0,  0.5, 0.0,
        -0.5, -0.5, 0.0,
        0.5, -0.5, 0.0,
    ];
    let mut vao = 0;
    let mut vbo = 0;

    unsafe {
        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);
        gl::BindVertexArray(vao);
        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            (vertices.len() * size_of::<f32>()) as isize,
            vertices.as_ptr() as *const _,
            gl::STATIC_DRAW);
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            (3 * size_of::<f32>()) as i32,
            std::ptr::null(),
        );
        gl::EnableVertexAttribArray(0);
    }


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
            gl::BindVertexArray(vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 3);

            window.swap_buffers();
        }
    }


}
