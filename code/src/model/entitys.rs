///La única entidad del modelo , las entidades son objetos dinámicos
/// en la simulación que se mueven por el sistema y actúan con los recursos
/// y con otras entidades
///
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Location {
    Room(usize),
    Connection { from: usize, to: usize },
    Outside,
}

pub struct Person {
    id: u32,
    //pos: (f32, f32, u32), //> x , y , piso
    location: Location, //> Esperando , evacuando y evacuado
                        //speed_mul: f32,     //> Multiplicador de velocida
}

impl Person {
    pub fn new(id: u32, room_id: usize) -> Self {
        Self {
            id,
            location: Location::Room(room_id),
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }
    pub fn is_active(&self) -> bool {
        !matches!(self.location, Location::Outside)
    }

    pub fn get_localtion(&self) -> Location {
        self.location
    }
    pub fn set_room(&mut self, room_id: usize) {
        self.location = Location::Room(room_id);
    }
    pub fn set_connection(&mut self, from: usize, to: usize) {
        self.location = Location::Connection { from, to }
    }
    pub fn set_inactive(&mut self) {
        self.location = Location::Outside;
    }
}
