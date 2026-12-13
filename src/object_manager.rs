use crate::triangle::Triangle;

pub(crate) struct ObjectManager {
    obj_list: Vec<Triangle>
}

impl ObjectManager {

    pub fn new() -> Self {
        return Self {
            obj_list: vec![],
        }
    }

    pub fn init_manager(&mut self) {
        self.obj_list.clear();
    }
    
    pub fn add_obj(&mut self, mut obj: Triangle) {
        obj.init();
        self.obj_list.push(obj);
    }
    
    pub fn clear_obj(&mut self) {
        self.obj_list.clear()
    }

    pub fn init_obj(&mut self) {
        for i in 0..self.obj_list.len() {
            let mut obj_option = self.obj_list.get_mut(i);
            match obj_option {
                None => {}
                Some(obj) => {
                    obj.init();
                }
            }
        }
    }

    pub fn update_obj(&mut self) {
        for i in 0..self.obj_list.len() {
            let mut obj_option = self.obj_list.get_mut(i);
            match obj_option {
                None => {}
                Some(obj) => {
                    obj.update()
                }
            }
        }
    }

    pub fn draw_obj(&mut self) {
        for i in 0..self.obj_list.len() {
            let mut obj_option = self.obj_list.get_mut(i);
            match obj_option {
                None => {}
                Some(obj) => {
                    obj.draw()
                }
            }
        }
    }


}