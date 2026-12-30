use core::ffi::c_void;
use core::ptr::{self, NonNull};
use core::mem::transmute;
use crate::{HB_SHARED_MAGIC, HB_SHARED_VERSION, HbShared};

const A_HEAP_FREESIZE: usize = 0x08417824;
const A_HEAP_LARGEST: usize = 0x0800cbb8;
const A_HEAP_ALLOC: usize = 0x0842b440;
const A_OP_DELETE: usize = 0x0842d86c;
const HEAP_MEM_OBJECT: i32 = 2;

type U32Void = extern "C" fn() -> u32;
type AllocFn = extern "C" fn(u32, i32) -> *mut core::ffi::c_void;
type FreeFn = extern "C" fn(*mut core::ffi::c_void);

struct Os;
impl Os{
    const fn new() -> Os {
        Os
    }
    fn free_bytes(&self) -> u32 {
        unsafe {
            transmute::<usize, U32Void>(A_HEAP_FREESIZE | 1)()
        }
    }

    fn largest_block(&self) -> u32 {
        unsafe {
            transmute::<usize, U32Void>(A_HEAP_LARGEST | 1)()
        }
    }

    fn alloc(&self, size: u32) -> Option<NonNull<u8>> {
        let p = unsafe {
            transmute::<usize, AllocFn>(A_HEAP_ALLOC | 1)(size, HEAP_MEM_OBJECT)
        };
        NonNull::new(p.cast())
    }

    unsafe fn free(&self, p:NonNull<u8>) {
        unsafe {
            transmute::<usize, FreeFn>(A_OP_DELETE | 1)(p.as_ptr().cast());
        }
    }

}

/// Base structure for creating OS Heap pointers
/// 
/// You can also create data here, as with other types
/// of memory allocation, but I highly recommend doing this
/// only for specific purpores
/// Becase...
/// KEEP IN MIND that 
/// YOU MUST allocate and release buffers YOURSELF,
/// othewise YOU MAY CREATE BUGS LIKE IN C/C++.
/// REMEMBER YOU ARE ESSENTIALLY HERE ON YOUR OWN.
pub struct Heap {
    os: Os
}

impl Heap {
    pub fn new() -> Heap {
        Heap {
            os: Os::new()
        }
    }

    pub fn free_bytes(&self) -> u32 {
        self.os.free_bytes()
    }

    pub fn largest_block(&self) -> u32 {
        self.os.largest_block()
    }

    pub fn alloc_raw(&self, len: u32) -> Option<NonNull<u8>> {
        if len == 0 {
            return None;
        }

        self.os.alloc(len)
    }

    /// Releases block of memory, allocated earlier in this heap
    /// 
    /// # Safety
    /// Pointer `p` needs to be getted by calling [`Heap::alloc_raw`] exactly this instance `Heap`.
    /// Memory on address `p` mustn't be released earlier (double-free).
    /// After call this function there mustn't be any active references or pointers on released memory.
    pub unsafe fn free_raw(&self, p: NonNull<u8>) {
        unsafe {
            self.os.free(p);
        }
    }
}

impl Default for Heap {
    fn default() -> Self {
        Heap::new()
    }
}

/// Scoped Type of data
/// 
/// This data lives until it goes out of scope in the code
/// in which it was defined. 
pub struct Scoped<'h> {
    heap: &'h Heap,
    ptr: NonNull<u8>,
    len: u32,    
}

impl<'h> Scoped<'h> {
    pub fn new(heap: &'h Heap, len: u32) -> Option<Self> {
        let ptr = heap.alloc_raw(len)?;
        Some(Scoped {
            heap,
            ptr,
            len
        })
    }

    pub fn len(&self) -> u32 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe {
            core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len as usize)
        }
    }
}

impl Drop for Scoped<'_> {
    fn drop(&mut self) {
        unsafe {
            self.heap.free_raw(self.ptr);
        }
    }
}

/// `AuxSlot` Type of data
/// 
/// This data lives until the `release()` method is executed 
/// or the application is closed.
pub struct AuxSlot {
    shared: NonNull<HbShared>,
}

impl AuxSlot {
    /// Creates an `AuxSlot` wrapper around a raw pointer to a shared [`HbShared`] structure
    /// 
    /// Returns `None`, if `shared` == `null` or not matching `magic` or `version`
    /// 
    /// # Safety
    /// If `shared` != `null`, it must be correctly aligned and points on valid, initialised instance [`HbShared`].
    /// Piece of memory, that `shared` points must remains vaild all lifetime returned `AuxSlot`.
    /// Access to field `aux_block` through methods `AuxSlot` mustn't call data races for any other threads, cores or hardware interrupts.
    pub unsafe fn from_shared(shared: *mut HbShared) -> Option<AuxSlot> {
        let shared = NonNull::new(shared)?;
        let (m, v) = unsafe { 
            ((*shared.as_ptr()).magic, (*shared.as_ptr()).version) 
        };
        if m != HB_SHARED_MAGIC || v != HB_SHARED_VERSION { 
            return None; 
        }
        Some(AuxSlot { 
            shared 
        })
    }

    fn cell(&self) -> *mut *mut c_void {
        unsafe { 
            ptr::addr_of_mut!((*self.shared.as_ptr()).aux_block) 
        }
    }
    fn read(&self) -> *mut c_void {
        unsafe { 
            self.cell().read_volatile() 
        }
    }
    fn write(&mut self, v: *mut c_void) {
        unsafe { 
            self.cell().write_volatile(v);
        }
    }

    pub fn is_empty(&self) -> bool { 
        self.read().is_null() 
    }

    pub fn release(&mut self, heap: &Heap) {
        let p = self.read();
        let Some(p) = NonNull::new(p.cast::<u8>()) else { 
            return 
        };
        self.write(ptr::null_mut());
        unsafe { 
            heap.free_raw(p);
        }
    }

    pub fn alloc_install<'s>(&'s mut self, heap: &Heap, len: u32) -> Option<&'s mut [u8]> {
        self.release(heap);
        let p = heap.alloc_raw(len)?;
        self.write(p.as_ptr().cast());
        Some(unsafe {
            core::slice::from_raw_parts_mut(p.as_ptr(), len as usize) 
        })
    }
}