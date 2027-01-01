//! European ability-bank and job-table experiments for a single additional race.
use super::{
    conditional_descriptor_bank_zero::BANK_ROOT,
    conditional_descriptor_banks::{Record, BANK_COUNTS, BANK_OFFSETS},
    metadata52,
    thumb_asm::{cond, Asm, Label},
};
use crate::{
    asset_pack::{valid_owner_name, Extension, ModAssetOwner, Segment},
    ffta_rom,
    mem::{MemMap, STOCK_EWRAM_BYTES},
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const ROM: u32 = 0x0800_0000;
const COUNT: u32 = 0x0cd938;
pub const FIRST_ADDED_RACE: u8 = BANK_OFFSETS.len() as u8 + 1;
const MAX_ROWS: usize = BANK_COUNTS[0];
const JOB_SCAN_START: u32 = 0x0cc3cc;
const JOB_SCAN_NEXT: u32 = 0x0cc558;
const JOB_LIST_ENTRY: u32 = 0x0cc37c;
const RESULT_DIALOGUE: u32 = 0x049884;
const REWARD_AP_COMPLETE: u32 = 0x04afa4;
const ABILITY_JOB_ENTRY: u32 = 0x0cce28;
const ABILITY_JOB_NEXT: u32 = 0x0cce7c;
const STOCK_LAST_JOB: u8 = 43;
const STOCK_JOB_FLAG_OFFSET: u8 = 3;
const JOB_LIST_CAPACITY: u8 = 12;
// The list uses the top bit of a byte for its discovery marker.
const JOB_ID_SPACE: usize = 0x80;
pub const JOB_DISCOVERY_KEY_BASE: u16 = 0x8000;
const STOCK_FLAGS: u32 = 0x0200_1f70;
const READ_FLAG: u32 = 0x0cce98;
const WRITE_FLAG: u32 = 0x0ccecc;
pub(super) const DISCOVERY_START: u32 = 0x0240_f010;
pub(super) const DISCOVERY_BYTES: usize = JOB_ID_SPACE / 8;
const JOB_MENU_ROW: u32 = 0x077758;
const JOB_MENU_REDRAW: u32 = 0x07792c;
const JOB_MENU_CONFIRM: u32 = 0x0792c8;
const STARTER_LOOP_SETUP: u32 = 0x00983c;

/// Stable owners of the added race and of the job IDs in its Flash payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceOwners {
    race: ModAssetOwner,
    jobs: BTreeMap<u8, ModAssetOwner>,
}

impl RaceOwners {
    pub fn new(race: ModAssetOwner, jobs: BTreeMap<u8, ModAssetOwner>) -> Result<Self, String> {
        let valid = |owner: &ModAssetOwner| {
            valid_owner_name(&owner.mod_id) && valid_owner_name(&owner.key)
        };
        if !valid(&race) {
            return Err("The added race needs a valid mod ID and stable key".into());
        }
        let first = metadata52::RECORD_COUNT as u8;
        if jobs.is_empty()
            || jobs.len() > JOB_ID_SPACE - metadata52::RECORD_COUNT
            || !jobs.keys().copied().eq(first..first + jobs.len() as u8)
        {
            return Err("The added race needs contiguous owned job IDs starting at 116 and ending by 127".into());
        }
        let mut identities = BTreeSet::new();
        for (&id, owner) in &jobs {
            if !valid(owner) {
                return Err(format!("Added job {id} needs a valid mod ID and stable key"));
            }
            if !identities.insert(owner) {
                return Err(format!(
                    "Job {id} repeats the owner and key {}:{}",
                    owner.mod_id, owner.key
                ));
            }
        }
        Ok(Self { race, jobs })
    }

    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"FFTA race ownership v1\0");
        let mut add = |id, owner: &ModAssetOwner| {
            hash.update([id, owner.mod_id.len() as u8]);
            hash.update(owner.mod_id.as_bytes());
            hash.update([owner.key.len() as u8]);
            hash.update(owner.key.as_bytes());
        };
        add(FIRST_ADDED_RACE, &self.race);
        for (&id, owner) in &self.jobs {
            add(id, owner);
        }
        hash.finalize().into()
    }
}

/// Compile the authenticated EUR development profile with one matching owner
/// for each job record. The caller must prepare the discovery workspace.
pub fn build_owned_race_probe(
    rom: &[u8],
    rows: &[Record],
    jobs: &[metadata52::Record],
    owners: &RaceOwners,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if jobs.len() != owners.jobs.len() {
        return Err("Every added job record needs a stable owner on its slot".into());
    }
    for (job, id) in jobs.iter().zip(owners.jobs.keys()) {
        let [first, last] = [job.bytes_20_33[0x0e], job.bytes_20_33[0x0f]];
        if first == 0 || last < first || usize::from(last) >= rows.len() {
            return Err(format!(
                "Job {id} needs an ordered range in the new race's ability bank"
            ));
        }
    }
    let mut segments = build_job_table_probe(rom, jobs, extension)?;
    let digest = ffta_rom::EUROPE_SHA256;
    let job_ids: Vec<_> = owners.jobs.keys().copied().collect();
    segments.extend(build_ability_bank(digest, rows, extension)?);
    segments.extend(build_job_list_probe(digest, &job_ids, extension)?);
    segments.extend(build_job_menu_probe(digest, extension)?);
    segments.extend(super::race_save_probe::build(digest, owners, extension)?);
    Ok(segments)
}

/// Append one generic race-24 starter to the original New Game loop. This
/// leaves the shared encounter header alone and uses a private template list.
pub fn build_starter_probe(
    rom: &[u8],
    job: u8,
    level: u8,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if !(metadata52::RECORD_COUNT as u8..JOB_ID_SPACE as u8).contains(&job)
        || !(1..=99).contains(&level)
    {
        return Err("The race starter needs an added job and a level from 1 to 99".into());
    }
    let catalog = super::encounter_unit_templates::Catalog::from_rom(rom)?.decoded;
    let stock: Vec<_> = catalog.records.iter().filter(|row| row.header_index == 28).collect();
    let mut starter = stock.get(2).filter(|row| row.byte00 == 1)
        .ok_or("Missing generic EUR starter template")?.source_bytes();
    if stock.len() != 6 {
        return Err("Unexpected EUR starting clan size".into());
    }
    starter[1..5].copy_from_slice(&[job, 0, level, 0]);
    // Keep the generic naming mode. A different job may reject inherited gear
    // or interpret the original learned ability slots differently.
    starter[0x08..0x12].fill(0);
    starter[0x14..0x2a].fill(0);
    let templates = stock.iter().flat_map(|row| row.source_bytes()).chain(starter).collect();
    let mut segments = Vec::new();
    let table = ROM + extension.add(&mut segments, templates)?;
    let mut setup = Asm::default();
    setup.mov(7, 7);
    setup.ldr_word(1, table);
    setup.jump(3, ROM + 0x00984a);
    let target = ROM + extension.add(&mut segments, setup.finish()?)?;
    let mut jump = Asm::default();
    jump.jump(3, target);
    segments.push(Segment { offset: STARTER_LOOP_SETUP, bytes: jump.finish()? });
    Ok(segments)
}

// Authenticated PC-relative loads of the original ability-bank pointer table.
const BANK_TABLE_LITERALS: [u32; 24] = [
    0x0269f8, 0x029af0, 0x029cd4, 0x02d340, 0x077274, 0x0772ac, 0x077308, 0x07e76c,
    0x07e7d4, 0x07e88c, 0x07eed4, 0x07ef9c, 0x07f08c, 0x0803bc, 0x080438, 0x0804d4,
    0x0d0994, 0x0d0adc, 0x0d0c04, 0x0d0d98, 0x0d0ed0, 0x0d0ee8, 0x0d0f54, 0x0d0f8c,
];

/// Build the additional ability bank and its count for a controlled EUR
/// workspace. Job assignment, race labels, menus and saves have separate
/// readers and need their own integration.
pub fn build_ability_bank(
    rom_sha256: &str,
    rows: &[Record],
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The additional race ability bank requires the exact European ROM".into());
    }
    if !(2..=MAX_ROWS).contains(&rows.len()) || rows[0].bytes() != [0; 8] {
        return Err(format!("The race ability bank needs an empty first row and 2 to {MAX_ROWS} rows"));
    }

    let mut segments = Vec::new();
    let added = extension.add(&mut segments, rows.iter().flat_map(Record::bytes).collect())?;
    let pointers = std::iter::once(BANK_ROOT)
        .chain(BANK_OFFSETS)
        .chain(std::iter::once(added))
        .flat_map(|offset| (ROM + offset).to_le_bytes())
        .collect();
    let table = ROM + extension.add(&mut segments, pointers)?;
    for offset in BANK_TABLE_LITERALS {
        segments.push(Segment { offset, bytes: table.to_le_bytes().to_vec() });
    }

    // Keep the original unsigned byte conversion and resume the original
    // count dispatch for every input other than the additional race.
    let mut count = Asm::default();
    let original = count.label();
    count.lsl(0, 0, 24);
    count.lsr(0, 0, 24);
    count.cmp(0, FIRST_ADDED_RACE);
    count.b_if(cond::NE, original);
    count.mov(0, rows.len() as u8);
    count.mov_hi(1, 14);
    count.bx(1);
    count.at(original);
    count.code(0xb500); // push {lr}
    count.sub(0, 1);
    count.jump(1, ROM + COUNT + 8);
    let count = ROM + extension.add(&mut segments, count.finish()?)?;
    let mut jump = Asm::default();
    jump.jump(1, count);
    segments.push(Segment { offset: COUNT, bytes: jump.finish()? });
    Ok(segments)
}

/// Give the added race independent job records in an authenticated EUR test
/// pack. The scratch jobs use the first free IDs, starting at 116. They must
/// refer to rows in the companion race ability bank.
pub fn build_job_table_probe(
    rom: &[u8],
    jobs: &[metadata52::Record],
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    let max_jobs = JOB_ID_SPACE - metadata52::RECORD_COUNT;
    if jobs.is_empty() || jobs.len() > max_jobs {
        return Err(format!("The additional race job table needs 1 to {max_jobs} jobs"));
    }
    if jobs.iter().any(|job| job.bytes_00_04[4] != FIRST_ADDED_RACE || job.routing != 0) {
        return Err("The additional race job table needs direct race 24 records".into());
    }

    let stock = metadata52::Catalog::from_rom(rom)?.decoded;
    let mut table = stock.source_bytes();
    table.extend(jobs.iter().flat_map(metadata52::Record::source_bytes));
    let mut segments = Vec::new();
    let table = ROM + extension.add(&mut segments, table)?;
    for &(_, offset) in metadata52::REFERENCES {
        segments.push(Segment { offset, bytes: table.to_le_bytes().to_vec() });
    }

    // The inverse lookup finds the first job covering an ability row. Keep
    // its original bound for every stock race and include new records for 24.
    let mut next = Asm::default();
    let stock_bound = next.label();
    let resume = next.label();
    next.copy(0, 6);
    next.add(0, 1);
    next.lsl(0, 0, 16);
    next.lsr(6, 0, 16);
    next.mov_hi(0, 8); // r8 is the input race.
    next.cmp(0, FIRST_ADDED_RACE);
    next.b_if(cond::NE, stock_bound);
    next.cmp(6, (metadata52::RECORD_COUNT + jobs.len() - 1) as u8);
    next.b(resume);
    next.at(stock_bound);
    next.cmp(6, (metadata52::RECORD_COUNT - 1) as u8);
    next.at(resume);
    next.jump(3, ROM + ABILITY_JOB_NEXT + 8);

    let target = ROM + extension.add(&mut segments, next.finish()?)?;
    let mut jump = Asm::default();
    jump.jump(3, target);
    segments.push(Segment { offset: ABILITY_JOB_NEXT, bytes: jump.finish()? });
    Ok(segments)
}

/// Select explicit job slots for race 24 in a controlled EUR workspace. The
/// scratch pack must supply a direct, non-alias race-24 record for each slot.
/// The stock scan and all other races keep their bounds. Prepare the scratch
/// discovery workspace before running this pack.
pub fn build_job_list_probe(
    rom_sha256: &str,
    job_ids: &[u8],
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The additional race job list requires the exact European ROM".into());
    }
    if job_ids.is_empty() || job_ids.len() > usize::from(JOB_LIST_CAPACITY) {
        return Err(format!(
            "The additional race job list needs 1 to {JOB_LIST_CAPACITY} jobs"
        ));
    }
    let mut jobs = job_ids.to_vec();
    jobs.sort_unstable();
    if jobs.windows(2).any(|pair| pair[0] == pair[1])
        || jobs
            .iter()
            .any(|id| !(STOCK_LAST_JOB + 1..JOB_ID_SPACE as u8).contains(id))
    {
        return Err(format!(
            "The additional race job list needs distinct jobs from {} to {}",
            STOCK_LAST_JOB + 1,
            JOB_ID_SPACE - 1
        ));
    }

    let mut segments = Vec::new();
    // The guest follows only the declared IDs, in descending order. Reading
    // every intervening record could enter the stock job-alias dispatch.
    let mut next_job = vec![0; JOB_ID_SPACE];
    for pair in jobs.windows(2) {
        next_job[usize::from(pair[1])] = pair[0];
    }
    let next_job = ROM + extension.add(&mut segments, next_job)?;
    let mut seed = Asm::default();
    let stock = seed.label();
    let start = seed.label();
    seed.mov_hi(0, 10); // r10 is the unit pointer.
    seed.ldrb(0, 0, 6);
    seed.cmp(0, FIRST_ADDED_RACE);
    seed.b_if(cond::NE, stock);
    seed.mov(1, jobs[jobs.len() - 1]);
    seed.ldr_word(0, u32::from(JOB_DISCOVERY_KEY_BASE));
    seed.add3(4, 1, 0);
    seed.b(start);
    seed.at(stock);
    seed.mov(1, STOCK_LAST_JOB);
    seed.copy(4, 1);
    seed.add(4, STOCK_JOB_FLAG_OFFSET);
    seed.at(start);
    seed.str_sp(1, 0x0c);
    seed.copy(2, 1);
    seed.jump(3, ROM + JOB_SCAN_START + 8);

    let mut next = Asm::default();
    let original_next = next.label();
    let advance = next.label();
    next.mov_hi(0, 10);
    next.ldrb(0, 0, 6);
    next.cmp(0, FIRST_ADDED_RACE);
    next.b_if(cond::NE, original_next);
    next.code(0x9a03); // ldr r2, [sp, #0x0c], current job
    next.ldr_word(3, next_job);
    next.ldrb_reg(2, 3, 2);
    next.ldr_word(0, u32::from(JOB_DISCOVERY_KEY_BASE));
    next.add3(4, 2, 0);
    next.b(advance);
    next.at(original_next);
    next.code(0x9a05); // ldr r2, [sp, #0x14], next job
    next.code(0x9c06); // ldr r4, [sp, #0x18], next job flag key
    next.at(advance);
    next.str_sp(2, 0x0c);
    next.cmp(2, 1);
    next.jump(3, ROM + JOB_SCAN_NEXT + 8);

    for (offset, routine) in [(JOB_SCAN_START, seed), (JOB_SCAN_NEXT, next)] {
        let target = ROM + extension.add(&mut segments, routine.finish()?)?;
        let mut jump = Asm::default();
        jump.jump(3, target);
        segments.push(Segment {
            offset,
            bytes: jump.finish()?,
        });
    }
    segments.extend(build_discovery_flags(extension)?);
    segments.extend(build_ap_discovery(extension)?);
    Ok(segments)
}

/// Use the template's stock battle-result lines for an added race.
#[doc(hidden)]
pub fn build_result_dialogue(
    rom: &[u8],
    template_race: u8,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if ffta_rom::digest(rom) != ffta_rom::EUROPE_SHA256 || !(1..=5).contains(&template_race) {
        return Err("The race dialogue needs an authenticated EUR ROM and a playable template race".into());
    }
    let mut code = Asm::default();
    let generic = code.label();
    let resume_generic = code.label();
    // The entry redirect preserves the flags from the original kind check.
    code.b_if(cond::EQ, generic);
    code.mov(4, 0x48);
    code.jump(3, ROM + 0x049890);
    code.at(generic);
    code.ldrb(0, 6, 6);
    code.cmp(0, FIRST_ADDED_RACE);
    code.b_if(cond::NE, resume_generic);
    code.mov(0, template_race);
    code.at(resume_generic);
    code.jump(3, ROM + 0x04988c);

    let mut segments = Vec::new();
    super::clan_roster_assets::redirect(
        &mut segments, extension, RESULT_DIALOGUE, 3, code,
    )?;
    Ok(segments)
}

fn build_ap_discovery(extension: &mut Extension) -> Result<Vec<Segment>, String> {
    let mut code = Asm::default();
    let resume = code.label();
    let call = code.label();
    code.mov_hi(0, 8); // The original AP loop keeps the unit in r8.
    code.ldrb(2, 0, 6);
    code.cmp(2, FIRST_ADDED_RACE);
    code.b_if(cond::NE, resume);
    code.code(0x9a13); // ldr r2, [sp, #0x4c], ability mastered this award
    code.cmp(2, 0);
    code.b_if(cond::EQ, resume);

    // Let the original class list apply mastery requirements and publish the
    // discoveries. Its twelve output bytes belong to this temporary call.
    code.code(0xb502); // push {r1, lr}
    code.code(0xb084); // sub sp, #16
    code.mov_hi(1, 13);
    code.ldr_word(3, (ROM + JOB_LIST_ENTRY) | 1);
    code.bl(call);
    code.code(0xb004); // add sp, #16
    code.code(0xbc06); // pop {r1, r2}
    code.mov_hi(14, 2);

    code.at(resume);
    code.ldr(0, 1, 0);
    code.ldr_word(3, 0x4c4);
    code.add3(0, 0, 3);
    code.code(0x4450); // add r0, r10, the recipient index
    code.jump(2, ROM + REWARD_AP_COMPLETE + 8);
    code.at(call);
    code.bx(3);

    let mut segments = Vec::new();
    let target = ROM + extension.add(&mut segments, code.finish()?)?;
    let mut jump = Asm::default();
    jump.jump(3, target);
    segments.push(Segment { offset: REWARD_AP_COMPLETE, bytes: jump.finish()? });
    Ok(segments)
}

/// Give the race discovery probe a separate bank on the stock clan profile.
/// The separate Flash probe can use the same prepared stock-clan workspace.
pub fn prepare_job_discovery_probe(bus: &mut MemMap) -> Result<(), String> {
    if bus.ewram.len() != STOCK_EWRAM_BYTES || ffta_rom::digest(&bus.rom) != ffta_rom::EUROPE_SHA256 {
        return Err("The race discovery probe requires a stock-size European workspace".into());
    }
    bus.ewram.resize(super::clan_save_assets::race_workspace_size(), 0);
    Ok(())
}

fn build_discovery_flags(extension: &mut Extension) -> Result<Vec<Segment>, String> {
    let mut read = Asm::default();
    let stock = read.label();
    let resume = read.label();
    read.code(0xb500); // push {lr}, as in the original flag reader
    read.lsl(0, 0, 16);
    read.ldr_word(3, u32::from(JOB_DISCOVERY_KEY_BASE));
    read.lsr(2, 0, 16);
    read.sub3(2, 2, 3);
    read.cmp(2, (JOB_ID_SPACE - 1) as u8);
    read.b_if(cond::HI, stock);
    read.lsl(0, 2, 16);
    read.ldr_word(1, DISCOVERY_START);
    read.b(resume);
    read.at(stock);
    read.ldr_word(1, STOCK_FLAGS);
    read.at(resume);
    read.lsr(2, 0, 19);
    read.jump(3, ROM + READ_FLAG + 8);

    let mut write = Asm::default();
    let stock = write.label();
    let resume = write.label();
    write.code(0xb500); // push {lr}, as in the original flag writer
    write.ldr_word(2, (ROM + WRITE_FLAG + 10) | 1);
    write.mov_hi(14, 2);
    write.lsl(0, 0, 16);
    write.lsl(1, 1, 16);
    write.ldr_word(2, u32::from(JOB_DISCOVERY_KEY_BASE));
    write.lsr(3, 0, 16);
    write.sub3(3, 3, 2);
    write.cmp(3, (JOB_ID_SPACE - 1) as u8);
    write.b_if(cond::HI, stock);
    write.lsl(0, 3, 16);
    write.ldr_word(2, DISCOVERY_START);
    write.b(resume);
    write.at(stock);
    write.ldr_word(2, STOCK_FLAGS);
    write.at(resume);
    write.lsr(3, 0, 19);
    write.bx(14);

    let mut segments = Vec::new();
    for (offset, register, code) in [(READ_FLAG, 3, read), (WRITE_FLAG, 2, write)] {
        let target = ROM + extension.add(&mut segments, code.finish()?)?;
        let mut jump = Asm::default();
        jump.jump(register, target);
        segments.push(Segment { offset, bytes: jump.finish()? });
    }
    Ok(segments)
}

fn branch_if_job_menu_race(code: &mut Asm, allowed: Label) {
    code.cmp(0, 5);
    code.b_if(cond::LS, allowed);
    code.cmp(0, FIRST_ADDED_RACE);
    code.b_if(cond::EQ, allowed);
}

/// Enable the original Change Jobs menu for a scratch race-24 unit. The
/// workspace must also include the race's descriptor, job and list tables.
pub fn build_job_menu_probe(
    rom_sha256: &str,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The additional race job menu requires the exact European ROM".into());
    }

    let mut row = Asm::default();
    let enabled = row.label();
    branch_if_job_menu_race(&mut row, enabled);
    row.jump(2, ROM + 0x0777b8);
    row.at(enabled);
    row.mov(0, 4);
    row.mov(1, 1);
    row.jump(2, ROM + JOB_MENU_ROW + 8);

    let mut redraw = Asm::default();
    let highlighted = redraw.label();
    let resume = redraw.label();
    redraw.ldrb(0, 1, 6);
    branch_if_job_menu_race(&mut redraw, highlighted);
    redraw.b(resume);
    redraw.at(highlighted);
    redraw.mov(7, 1);
    redraw.at(resume);
    redraw.jump(2, ROM + JOB_MENU_REDRAW + 8);

    let mut confirm = Asm::default();
    let select = confirm.label();
    confirm.ldrb(0, 0, 6);
    branch_if_job_menu_race(&mut confirm, select);
    confirm.jump(1, ROM + 0x07935c);
    confirm.at(select);
    confirm.ldr_word(1, ROM + 0x0792d8);
    confirm.ldr(1, 1, 0);
    confirm.jump(2, ROM + JOB_MENU_CONFIRM + 8);

    let mut segments = Vec::new();
    for (offset, register, code) in [
        (JOB_MENU_ROW, 2, row),
        (JOB_MENU_REDRAW, 2, redraw),
        (JOB_MENU_CONFIRM, 1, confirm),
    ] {
        let target = ROM + extension.add(&mut segments, code.finish()?)?;
        let mut jump = Asm::default();
        jump.jump(register, target);
        segments.push(Segment { offset, bytes: jump.finish()? });
    }
    Ok(segments)
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 12] = [
    (COUNT, COUNT..0x0cd9e8),
    (JOB_SCAN_START, 0x0cc37c..0x0cc57c),
    (JOB_SCAN_NEXT, 0x0cc37c..0x0cc57c),
    (ABILITY_JOB_NEXT, ABILITY_JOB_ENTRY..0x0cce98),
    (JOB_MENU_ROW, 0x077748..0x077818),
    (JOB_MENU_REDRAW, 0x077818..0x077a90),
    (JOB_MENU_CONFIRM, 0x078dd0..0x079d68),
    (READ_FLAG, READ_FLAG..WRITE_FLAG),
    (WRITE_FLAG, WRITE_FLAG..0x0ccf00),
    (RESULT_DIALOGUE, 0x048904..0x04bb00),
    (REWARD_AP_COMPLETE, 0x048904..0x04bb00),
    (STARTER_LOOP_SETUP, 0x0097f0..0x009914),
];
