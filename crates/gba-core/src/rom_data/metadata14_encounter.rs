//! EUR encounter constructor and cleanup for paged authored guests.
use super::*;
use crate::asset_pack::{EXTENSION_START, GUEST_END};
use crate::rom_data::{
    clan_roster_assets::redirect, clan_save_assets::call,
    encounter_unit_templates, thumb_asm::{cond, Asm},
};

const ROM: u32 = 0x0800_0000;
const DESCRIPTOR: u32 = PAGED_END;
pub(crate) const ENCOUNTER_REQUEST: u32 = DESCRIPTOR + 4;
pub(crate) const ENCOUNTER_RELEASE: u32 = DESCRIPTOR + 8;
const SCRATCH: u32 = DESCRIPTOR + 12;
pub(crate) const RECRUIT_REQUEST: u32 = SCRATCH + encounter_unit_templates::RECORD_BYTES as u32;
pub(super) const RECRUIT_SLOT: u32 = RECRUIT_REQUEST + 4;
pub(in crate::rom_data) const RECRUIT_CANDIDATE: u32 = RECRUIT_REQUEST + 8;
pub(crate) const CLAN_RELEASE_REQUEST: u32 = RECRUIT_CANDIDATE + 4;
pub(crate) const SPEAKER_REQUEST: u32 = CLAN_RELEASE_REQUEST + 4;
pub(in crate::rom_data) const SPEAKER_COMMAND: u32 = SPEAKER_REQUEST + 4;
pub(super) const WORK_BYTES: usize = 36 + encounter_unit_templates::RECORD_BYTES;
const REQUEST_MAGIC: &[u8; 8] = b"FFTAENCT";
const HEADER_BYTES: u32 = 20;
const ENTRY_BYTES: u32 = 8;
const CONSTRUCTOR: u32 = 0x0ccf9c;
const CLEAR_GUEST: u32 = 0x128210;
const DISMISS_CLAN: u32 = 0x06424c;
const CLEAR_RECRUIT_OFFER: u32 = 0x0835d4;
pub(crate) const ENCOUNTER_CODE_CHANGES: [(u32, std::ops::Range<u32>); 5] = [
    (CONSTRUCTOR, 0x0ccf9c..0x0cd4d8),
    (CLEAR_GUEST, 0x12816c..0x12822e),
    (0x129238, 0x1291f8..0x129282), // Previous experimental packs.
    (DISMISS_CLAN, 0x064204..0x06441a),
    (CLEAR_RECRUIT_OFFER, 0x082bd8..0x083618),
];

pub(in crate::rom_data) fn build_recruit_offer_release(
    extension: &mut Extension, segments: &mut Vec<Segment>,
) -> Result<(), String> {
    let mut code = Asm::default();
    let branch = code.label();
    let resume = code.label();
    // The original prompt cleanup clears the entire candidate at r1.
    // Remember its slot so another record cannot clear this reservation.
    code.ldrb(3, 1, 4);
    code.code(0xb408); // push {r3}
    code.mov_hi(0, 13);
    code.add(0, 0x20); // Original sp+0x1c, adjusted for the push.
    code.ldr_word(2, 0x0100_0084);
    call(&mut code, branch, 0x0814_5231);
    code.code(0xbc08); // pop {r3}
    code.ldr_word(1, RECRUIT_SLOT);
    code.ldr(2, 1, 0);
    code.cmp_reg(2, 3);
    code.b_if(cond::NE, resume);
    code.mov(0, 0);
    code.str(0, 1, 0);
    code.at(resume);
    code.jump(3, ROM + CLEAR_RECRUIT_OFFER + 8);
    code.at(branch);
    code.bx(3);
    redirect(segments, extension, CLEAR_RECRUIT_OFFER, 3, code)
}

pub(in crate::rom_data) fn build_clan_release(
    extension: &mut Extension, segments: &mut Vec<Segment>,
) -> Result<(), String> {
    let mut code = Asm::default();
    code.ldr_word(2, CLAN_RELEASE_REQUEST);
    code.str(7, 2, 0);
    // Replay the argument setup for the existing dismissal fill.
    code.ldr(2, 4, 0);
    code.copy(0, 7);
    code.mov(1, 132);
    code.lsl(1, 1, 1);
    code.jump(3, ROM + DISMISS_CLAN + 8);
    redirect(segments, extension, DISMISS_CLAN, 3, code)
}

impl PagedCharacters {
    pub(in crate::rom_data) fn build_pointer_registry(
        &self, descriptors: &BTreeMap<u32, u16>, extension: &mut Extension, segments: &mut Vec<Segment>,
    ) -> Result<u32, String> {
        let mut bytes = REQUEST_MAGIC.to_vec();
        bytes.extend(self.catalog.to_le_bytes());
        bytes.extend(u32::from(self.last).to_le_bytes());
        bytes.extend(u32::try_from(descriptors.len()).map_err(|_| "Too many paged descriptors")?.to_le_bytes());
        for (&pointer, &id) in descriptors {
            if !valid_descriptor(pointer) || !(FIRST_LOGICAL_ID..=self.last).contains(&id) {
                return Err("Invalid paged encounter descriptor or logical ID".into());
            }
            bytes.extend(pointer.to_le_bytes());
            bytes.extend(u32::from(id).to_le_bytes());
        }
        extension.add(segments, bytes)
    }

    /// Link the guest descriptors used by the EUR encounter constructor.
    /// An unlisted pointer takes the original constructor path.
    pub fn build_encounter_dispatch(
        &self, descriptors: &BTreeMap<u32, u16>, extension: &mut Extension, segments: &mut Vec<Segment>,
    ) -> Result<(), String> {
        if descriptors.is_empty() {
            return Ok(());
        }
        let registry = self.build_pointer_registry(descriptors, extension, segments)?;

        let mut construct = Asm::default();
        let original = construct.label();
        let failed = construct.label();
        // Preserve the caller's level in r2 while looking up its descriptor.
        construct.code(0xb404); // push {r2}
        construct.ldr_word(2, DESCRIPTOR);
        construct.str(1, 2, 0);
        construct.ldr_word(3, registry);
        construct.str(3, 2, 4);
        construct.ldr(3, 2, 0);
        construct.code(0xbc04); // pop {r2}
        construct.cmp(3, 0);
        construct.b_if(cond::EQ, original);
        construct.add(3, 1); // The failure sentinel is FFFFFFFF.
        construct.b_if(cond::EQ, failed);
        construct.sub(3, 1);
        construct.copy(1, 3);
        construct.at(original);
        // Replay the four instructions displaced by the long branch.
        construct.code(0xb5f0); // push {r4, r5, r6, r7, lr}
        construct.mov_hi(7, 10);
        construct.mov_hi(6, 9);
        construct.mov_hi(5, 8);
        construct.jump(3, 0x080c_cfa4);
        construct.at(failed);
        construct.bx(14);
        redirect(segments, extension, CONSTRUCTOR, 3, construct)?;

        let mut clear = Asm::default();
        let branch = clear.label();
        // The empty-slot branch rejoins at 0812821C, so keep that
        // continuation intact and replace only the fill argument setup.
        clear.ldr(2, 0, 0);
        clear.copy(0, 4);
        clear.mov(1, 132);
        clear.lsl(1, 1, 1);
        clear.ldrb(3, 4, 4);
        clear.code(0xb408); // Preserve the ID across the original fill.
        call(&mut clear, branch, 0x0814_5c11);
        clear.code(0xbc02); // pop {r1}
        clear.ldr_word(2, DESCRIPTOR);
        clear.str(4, 2, 0);
        clear.str(1, 2, 8);
        clear.jump(3, 0x0812_821c);
        clear.at(branch);
        clear.bx(3);
        redirect(segments, extension, CLEAR_GUEST, 3, clear)
    }

    fn select_encounter_slot(&self, bus: &mut MemMap, id: u16) -> Result<u8, String> {
        let slots = FIRST_AUTHORED_ID..=LAST_AUTHORED_ID;
        if let Some(slot) = slots.clone().find(|&slot| self.binding(bus, slot) == Some(id)) {
            self.bind_released(bus, slot, id)?;
            return Ok(slot);
        }
        let occupied = live_slots(bus);
        let mut unused = None;
        let mut released = None;
        for slot in slots.filter(|&slot| !occupied[usize::from(slot)]) {
            let current = bus.read16(PAGED_IDS + u32::from(slot) * 2);
            if current & RELEASED != 0 {
                released = Some(slot);
                break;
            }
            if current == 0 && unused.is_none() {
                unused = Some(slot);
            }
        }
        let slot = released.or(unused).ok_or("No free character slot for the encounter")?;
        self.bind_released(bus, slot, id)?;
        Ok(slot)
    }
}

fn valid_descriptor(pointer: u32) -> bool {
    (ROM..=ROM + GUEST_END - encounter_unit_templates::RECORD_BYTES as u32).contains(&pointer)
}

fn lookup(pack: &AssetPack, registry: u32, descriptor: u32) -> Result<Option<(PagedCharacters, u16)>, String> {
    let word = |at: u32| -> Result<u32, String> {
        let mut bytes = [0; 4];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = pack.byte(at as usize + i).ok_or("Incomplete encounter registry")?;
        }
        Ok(u32::from_le_bytes(bytes))
    };
    if !(EXTENSION_START..=GUEST_END - HEADER_BYTES).contains(&registry)
        || !REQUEST_MAGIC.iter().enumerate().all(|(i, &byte)| pack.byte(registry as usize + i) == Some(byte))
    {
        return Err("Invalid encounter registry".into());
    }
    let catalog = word(registry + 8)?;
    let last = u16::try_from(word(registry + 12)?).ok().filter(|id| (FIRST_LOGICAL_ID..=LAST_LOGICAL_ID).contains(id))
        .ok_or("Invalid encounter catalog extent")?;
    let table = registry + HEADER_BYTES;
    let mut high = word(registry + 16)?;
    if high > (GUEST_END - table) / ENTRY_BYTES {
        return Err("Invalid encounter registry extent".into());
    }
    let mut low = 0;
    while low < high {
        let middle = low + (high - low) / 2;
        let at = table + middle * ENTRY_BYTES;
        match word(at)?.cmp(&descriptor) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => {
                let id = u16::try_from(word(at + 4)?).map_err(|_| "Invalid encounter character ID")?;
                return Ok(Some((PagedCharacters { catalog, last }, id)));
            }
        }
    }
    Ok(None)
}

pub(crate) fn serve_encounter_request(bus: &mut MemMap, registry: u32) {
    let descriptor = bus.read32(DESCRIPTOR);
    let response = (|| {
        let pack = bus.asset_pack().ok_or("Missing paged encounter asset pack")?;
        let Some((table, id)) = lookup(pack, registry, descriptor)? else { return Ok(0) };
        if !valid_descriptor(descriptor) {
            return Err("Invalid paged encounter descriptor".into());
        }
        let slot = table.select_encounter_slot(bus, id)?;
        let mut bytes = std::array::from_fn::<_, { encounter_unit_templates::RECORD_BYTES }, _>(|i| {
            bus.read8(descriptor + i as u32)
        });
        bytes[0] = slot;
        for (i, byte) in bytes.into_iter().enumerate() {
            bus.write8(SCRATCH + i as u32, byte);
        }
        Ok::<u32, String>(SCRATCH)
    })();
    bus.write32(DESCRIPTOR, response.unwrap_or_else(|error| {
        eprintln!("Cannot construct a paged encounter character: {error}");
        u32::MAX
    }));
}

pub(crate) fn serve_recruit_request(bus: &mut MemMap, registry: u32) {
    let response = (|| {
        let candidate = bus.read32(RECRUIT_CANDIDATE);
        let pack = bus.asset_pack().ok_or("Missing paged recruit asset pack")?;
        let Some((table, id)) = lookup(pack, registry, candidate)? else { return Ok(0) };
        // A new offer takes over the singleton offer reservation. A unit that
        // joined the clan continues to hold its slot through its live record.
        bus.write32(RECRUIT_SLOT, 0);
        let slot = table.select_encounter_slot(bus, id)?;
        let at = PAGED_IDS + u32::from(slot) * 2;
        let flags = bus.read16(at);
        if flags & PINNED == 0 {
            bus.write16(at, flags | RELEASED);
        }
        bus.write32(RECRUIT_SLOT, u32::from(slot));
        Ok::<u32, String>(u32::from(slot))
    })();
    bus.write32(RECRUIT_CANDIDATE, response.unwrap_or_else(|error| {
        eprintln!("Cannot construct a paged recruit: {error}");
        u32::from(u8::MAX)
    }));
}

pub(crate) fn serve_speaker_request(bus: &mut MemMap, registry: u32) {
    let response = (|| {
        let command = bus.read32(SPEAKER_COMMAND);
        let pack = bus.asset_pack().ok_or("Missing paged speaker asset pack")?;
        let Some((table, id)) = lookup(pack, registry, command)? else { return Ok(0) };
        if let Some(slot) = (FIRST_AUTHORED_ID..=LAST_AUTHORED_ID)
            .find(|&slot| table.binding(bus, slot) == Some(id))
        {
            return Ok(u32::from(slot));
        }
        let slot = table.select_encounter_slot(bus, id)?;
        // The dialogue handler consumes the row synchronously and retains
        // only its portrait or an existing live unit pointer.
        release_slot(bus, slot);
        Ok::<u32, String>(u32::from(slot))
    })();
    bus.write32(SPEAKER_COMMAND, response.unwrap_or_else(|error| {
        eprintln!("Cannot resolve a paged speaker: {error}");
        u32::from(u8::MAX)
    }));
}

pub(crate) fn serve_guest_release(bus: &mut MemMap, value: u32) {
    let Ok(slot) = u8::try_from(value) else { return };
    if !(FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(&slot) {
        return;
    }
    let unit = bus.read32(DESCRIPTOR);
    if !(OTHER_UNITS..OTHER_UNITS + OTHER_SLOTS * SLOT_STRIDE).contains(&unit)
        || (unit - OTHER_UNITS) % SLOT_STRIDE != 0
        || bus.read8(unit + 4) != 0
        || record_slots(bus)[usize::from(slot)]
    {
        return;
    }
    release_slot(bus, slot);
}

pub(crate) fn serve_clan_release(bus: &mut MemMap, unit: u32) {
    use crate::rom_data::clan_save_assets::{workspace_capacity, ROSTER_ALIAS};
    let capacity = workspace_capacity(bus);
    let valid = |base, count| unit.checked_sub(base)
        .is_some_and(|offset| offset < count * SLOT_STRIDE && offset % SLOT_STRIDE == 0);
    if !valid(CLAN_UNITS, CLAN_SLOTS) && !(capacity > CLAN_SLOTS && valid(ROSTER_ALIAS, capacity)) {
        return;
    }
    let slot = bus.read8(unit + 4);
    if (FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(&slot) {
        release_slot(bus, slot);
        if bus.read32(RECRUIT_SLOT) == u32::from(slot) {
            bus.write32(RECRUIT_SLOT, 0);
        }
    }
}

fn release_slot(bus: &mut MemMap, slot: u8) {
    let address = PAGED_IDS + u32::from(slot) * 2;
    let id = bus.read16(address);
    if id != 0 && id & PINNED == 0 {
        bus.write16(address, id | RELEASED);
    }
}
