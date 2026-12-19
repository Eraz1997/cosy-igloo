use crate::managers::servo::ServoManager;

pub struct State<'a> {
    pub servo_manager: ServoManager<'a>,
}
