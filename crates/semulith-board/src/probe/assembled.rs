//! A machine that is put together from a description, as the judge of the probes sees it.
use super::*;
use crate::assembled::Assembled;
use crate::finisher::Finisher;

impl Board for Assembled {
    fn inputs(&self) -> Inputs {
        Assembled::inputs(self)
    }

    fn tick(&mut self, hart: &mut ArchitecturalState) {
        self.between(hart);
    }

    fn asked(&self) -> Option<Ask> {
        self.finisher().and_then(Finisher::asked)
    }

    fn ram(&self, addr: u64, out: &mut [u8]) -> bool {
        self.read_ram(addr, out).is_ok()
    }

    fn output(&mut self, place: Place) -> Vec<Vec<u8>> {
        match place {
            Place::Uart0 => vec![self.console().to_vec()],
            Place::Disk0 => {
                let disk = self.disk().cloned();
                disk.map(|disk| disk.power_off()).into_iter().collect()
            }
            Place::Net0 => {
                let sent = self.take_sent().into_iter();
                sent.map(|it| passage(it.tick, &it.packet)).collect()
            }
            _ => Vec::new(),
        }
    }
}
