use super::*;
use windows_sys::Win32::System::Memory::{
    VirtualAlloc, VirtualFree, VirtualProtect, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_GUARD,
    PAGE_NOACCESS, PAGE_READWRITE,
};

// RuntimeScene, its parent and the animation system need separately protected
// pages. Use only our own mappings, including when an assertion unwinds.
struct Page(usize);

impl Page {
    fn at(base: usize) -> Self {
        // Look in one small band so another DLL using the preferred address
        // cannot silently change the address class being exercised.
        for offset in 0..16 {
            let addr = base + offset * 0x10000;
            // SAFETY: VirtualAlloc reserves unused addresses only.
            let p =
                unsafe { VirtualAlloc(addr as _, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
            if !p.is_null() {
                return Page(p as usize);
            }
        }
        panic!("could not reserve a test page near {base:#x}");
    }

    fn write(&self, offset: usize, word: usize) {
        assert!(offset <= 4096 - size_of::<usize>() && offset.is_multiple_of(align_of::<usize>()));
        // SAFETY: an aligned word in the live mapping, called only while writable.
        unsafe { ((self.0 + offset) as *mut usize).write(word) };
    }

    fn protect(&self, protection: u32) {
        let mut old = 0;
        // SAFETY: change just the page owned by this fixture.
        assert_ne!(
            unsafe { VirtualProtect(self.0 as _, 4096, protection, &mut old) },
            0
        );
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        // SAFETY: single owner of this allocation, no accesses after the test.
        assert_ne!(unsafe { VirtualFree(self.0 as _, 0, MEM_RELEASE) }, 0);
    }
}

// The only test double is worldAnimationSystem::GetType. Class::class_name
// reads the CName at +0x18. Both class records live for the whole process.
static SYSTEM: [u64; 4] = [0, 0, 0, fnv1a64(b"worldAnimationSystem")];
static WRONG: [u64; 4] = [0, 0, 0, fnv1a64(b"anotherSystem")];

unsafe extern "C" fn get_type(object: usize, _: usize, _: usize, _: usize) -> *const u64 {
    // SAFETY: the test puts a static class pointer after the vtable pointer.
    unsafe { *((object + 8) as *const *const u64) }
}

#[test]
fn scene_chain_validates_addresses_type_and_access() {
    assert_eq!(try_known_chain(0), 0);
    let table = [0, get_type as *const () as usize];
    let parent = Page::at(0x200_0000_0000);
    let system = Page::at(0x201_0000_0000);
    system.write(0, table.as_ptr() as usize);
    for address in [0x2000_0000, 0x2_0000_0000, 0x202_0000_0000] {
        let scene = Page::at(address);
        scene.write(0x8, parent.0);
        parent.write(0x38, system.0);
        system.write(8, SYSTEM.as_ptr() as usize);
        assert_eq!(try_known_chain(scene.0), system.0);

        system.write(8, WRONG.as_ptr() as usize);
        assert_eq!(try_known_chain(scene.0), 0);
        system.write(8, SYSTEM.as_ptr() as usize);
        system.protect(PAGE_NOACCESS);
        assert_eq!(try_known_chain(scene.0), 0);
        system.protect(PAGE_READWRITE);
        parent.protect(PAGE_READWRITE | PAGE_GUARD);
        assert_eq!(try_known_chain(scene.0), 0);
        parent.protect(PAGE_READWRITE);
        assert_eq!(try_known_chain(scene.0), system.0);

        // Scene addresses have no floor. Only heap candidates are gated:
        // 4 GiB on Wine, 1 TiB on Windows. Do not lower the engine's guard.
        let allowed = address
            >= if running_under_wine() {
                1 << 32
            } else {
                1 << 40
            };
        let candidate = Page::at(address + 0x10_0000);
        candidate.write(0, table.as_ptr() as usize);
        candidate.write(8, SYSTEM.as_ptr() as usize);
        parent.write(0x38, candidate.0);
        assert_eq!(
            try_known_chain(scene.0),
            if allowed { candidate.0 } else { 0 }
        );
        parent.write(0x38, 0);
        assert_eq!(try_known_chain(scene.0), 0);
        candidate.write(0x38, system.0);
        scene.write(0x8, candidate.0);
        assert_eq!(try_known_chain(scene.0), if allowed { system.0 } else { 0 });
        scene.write(0x8, 1);
        assert_eq!(try_known_chain(scene.0), 0);
        scene.write(0x8, parent.0);
        parent.write(0x38, system.0);
        scene.protect(PAGE_NOACCESS);
        assert_eq!(try_known_chain(scene.0), 0);
    }
}
