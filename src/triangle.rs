use gl::types::GLuint;

pub struct Triangle {
    name: String,
    dead: bool,
    vertices: [f32; 9],
    vao: GLuint,
    vbo: GLuint
}

impl Triangle {

    pub fn new() -> Self {
        return Self {
            name: "Triangle".to_string(),
            dead: false,
            vertices: [
                0.0,  0.5, 0.0,
                -0.5, -0.5, 0.0,
                0.5, -0.5, 0.0,
            ],
            vao: 0,
            vbo: 0,
        }
    }

    pub fn init(&mut self) -> bool {
        unsafe {
            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);
            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (self.vertices.len() * size_of::<f32>()) as isize,
                self.vertices.as_ptr() as *const _,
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

        return true;
    }

    pub fn update(&mut self) {

    }

    pub fn draw(&mut self) {
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
        }
    }

    pub fn release(&mut self) {

    }

    pub fn get_name(&mut self) -> &mut str {
        return self.name.as_mut();
    }

    pub fn is_dead(&mut self) -> bool {
        return self.dead;
    }
}