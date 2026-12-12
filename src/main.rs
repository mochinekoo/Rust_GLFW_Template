use std::ffi::CString;
use std::fs;
use glfw::{Action, Context, Key};

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors)
        .expect("GLFWの初期化に失敗しました");

    let (mut window, events) =
        glfw.create_window(
            1280,
            720,
            "Game",
            glfw::WindowMode::Windowed).unwrap();

    window.make_current();
    window.set_key_polling(true);

    gl::load_with(|s| {
        window.get_proc_address(s)
            .map_or(std::ptr::null(), |p| p as *const _)
    });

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

    let vertexShader = CString::new(fs::read_to_string("Vertex.glsl").unwrap()).unwrap();
    let fragmentShader = CString::new(fs::read_to_string("Fragment.glsl").unwrap()).unwrap();

    unsafe {
        let vs = gl::CreateShader(gl::VERTEX_SHADER);
        gl::ShaderSource(
            vs, 1, &vertexShader.as_ptr(),
            std::ptr::null()
        );
        gl::CompileShader(vs);

        let fs = gl::CreateShader(gl::FRAGMENT_SHADER);
        gl::ShaderSource(
            fs, 1, &fragmentShader.as_ptr(),
            std::ptr::null()
        );
        gl::CompileShader(fs);

        let program = gl::CreateProgram();
        gl::AttachShader(program, vs);
        gl::AttachShader(program, fs);
        gl::LinkProgram(program);

        gl::DeleteShader(vs);
        gl::DeleteShader(fs);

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

            gl::UseProgram(program);
            gl::BindVertexArray(vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 3);

            window.swap_buffers();
        }
    }


}
