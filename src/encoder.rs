use embassy_stm32::timer::GeneralInstance4Channel;
use embassy_stm32::timer::qei::Qei;

pub struct Encoder<'d, T:GeneralInstance4Channel> {
    qei: Qei<'d, T>,
    prev: u16,
}
impl<'d, T:GeneralInstance4Channel> Encoder<'d, T> {
    pub fn new(qei: Qei<'d, T>) -> Self{
        let prev = qei.count();
        Self {
            qei,
            prev,
        }
    }

    pub fn read_delta(&mut self) -> i16 {
        let now = self.qei.count();
        let delta = now.wrapping_sub(self.prev) as i16;
        self.prev = now;

        delta
    }
    pub fn count(&self) -> u16 {
        self.qei.count()
    }
}