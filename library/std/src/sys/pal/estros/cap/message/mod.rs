use crate::sys::{cap::Capability, syscalls};

/// TODO: doc
#[stable(feature = "estros", since = "1.0.0")]
pub struct Message {
    cid: u64,
    mid: u64,
}

impl Message {
    /// TODO: DOC
    #[stable(feature = "estros", since = "1.0.0")]
    pub unsafe fn from_raw(cap_id: u64, mid: u64) -> Self {
        Message { cid: cap_id, mid }
    }
    /// TODO: DOC
    #[stable(feature = "estros", since = "1.0.0")]
    pub fn read_bytes(&self, buf: &mut [u8]) -> Option<usize> {
        let ret;
        unsafe { ret = syscalls::read_message(self.cid, self.mid, buf.as_mut_ptr(), buf.len()) }
        if (ret as i64) < 0 { None } else { Some(ret as usize) }
    }
    /// TODO: DOC
    #[stable(feature = "estros", since = "1.0.0")]
    pub fn read_caps(&self) -> Vec<Capability> {
        let ret;
        let mut idbuf = [0 as u64; 16];
        unsafe {
            ret = syscalls::read_message_caps(
                self.cid,
                self.mid,
                idbuf.as_mut_ptr() as *mut u8,
                idbuf.len(),
            )
        }

        if (ret as i64) < 0 {
            Vec::new()
        } else {
            let mut vec = Vec::with_capacity(ret as usize);
            unsafe {
                for i in 0..ret {
                    vec.push(Capability::from_id(idbuf[i as usize]));
                }
            }
            vec
        }
    }
    /// TODO: DOC
    #[stable(feature = "estros", since = "1.0.0")]
    pub fn drain(&self) -> Option<Vec<u8>> {
        // the kernel closes the channel once a message has been fully consumed;
        // that means "no more data", not "something went wrong"
        const ERR_CLOSED: i64 = -5;
        let mut out = Vec::new();
        let mut buf = [0u8; 64];
        loop {
            let ret = unsafe {
                syscalls::read_message(self.cid, self.mid, buf.as_mut_ptr(), buf.len()) as i64
            };
            if ret < 0 {
                return if ret == ERR_CLOSED { Some(out) } else { None };
            }
            let n = ret as usize;
            out.extend_from_slice(&buf[..n]);
            if n < buf.len() {
                break;
            }
        }
        Some(out)
    }
}
