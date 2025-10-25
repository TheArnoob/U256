use crate::u256::u256;

pub trait IntoU256 {
    fn into_u256(&self) -> u256;
}

impl IntoU256 for u8 {
    fn into_u256(&self) -> u256 {
        u256 {
            left: 0,
            right: (*self).into(),
        }
    }
}

impl IntoU256 for u16 {
    fn into_u256(&self) -> u256 {
        u256 {
            left: 0,
            right: (*self).into(),
        }
    }
}

impl IntoU256 for u32 {
    fn into_u256(&self) -> u256 {
        u256 {
            left: 0,
            right: (*self).into(),
        }
    }
}

impl IntoU256 for u64 {
    fn into_u256(&self) -> u256 {
        u256 {
            left: 0,
            right: (*self).into(),
        }
    }
}

impl IntoU256 for u128 {
    fn into_u256(&self) -> u256 {
        u256 {
            left: 0,
            right: *self,
        }
    }
}

impl IntoU256 for u256 {
    fn into_u256(&self) -> u256 {
        *self
    }
}
