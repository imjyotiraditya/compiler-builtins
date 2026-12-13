#[cfg(not(feature = "unstable-public-internals"))]
pub(crate) use crate::int::specialized_div_rem::*;
#[cfg(feature = "unstable-public-internals")]
pub use crate::int::specialized_div_rem::*;

intrinsics! {
    #[maybe_use_optimized_c_shim]
    #[arm_aeabi_alias = __aeabi_uidiv]
    /// Returns `n / d`
    pub extern "C" fn __udivsi3(n: u32, d: u32) -> u32 {
        u32_div_rem(n, d).0
    }

    #[maybe_use_optimized_c_shim]
    /// Returns `n % d`
    pub extern "C" fn __umodsi3(n: u32, d: u32) -> u32 {
        u32_div_rem(n, d).1
    }
}

#[cfg(not(target_arch = "avr"))]
intrinsics! {
    #[maybe_use_optimized_c_shim]
    /// Returns `n / d` and sets `*rem = n % d`
    pub extern "C" fn __udivmodsi4(n: u32, d: u32, rem: Option<&mut u32>) -> u32 {
        let quo_rem = u32_div_rem(n, d);
        if let Some(rem) = rem {
            *rem = quo_rem.1;
        }
        quo_rem.0
    }
}

// Reduced Tiny cores have no R0..R15 and a different calling convention, so
// they use the generic implementation below.
#[cfg(all(target_arch = "avr", not(target_feature = "tinyencoding")))]
intrinsics! {
    #[unsafe(naked)]
    pub unsafe extern "C" fn __udivmodsi4() {
        // compute unsigned 32-bit `n / d` and `n % d`.
        //
        // Unlike the 8- and 16-bit routines, this one is not an [exception to
        // GCC's calling convention](https://gcc.gnu.org/wiki/avr-gcc#Exceptions_to_the_Calling_Convention):
        // it has the registers of `extern "C" fn(n: u32, d: u32) -> u64`, with
        // the quotient in the low half, and clobbers only call-used registers.
        // Inputs:
        //     R22..R25: dividend (low byte first)
        //     R18..R21: divisor
        // Outputs:
        //     R18..R21: quotient  (dividend / divisor)
        //     R22..R25: remainder (dividend % divisor)
        // Clobbers:
        //     R0: loop counter
        //     R26, R27, R30, R31: divisor
        core::arch::naked_asm!(
            // This assembly routine implements the [long division](https://en.wikipedia.org/wiki/Division_algorithm#Long_division) algorithm.
            // Bits shift out of the dividend and into the quotient, so R18..R21 are used for both.
            // MOV rather than MOVW, which the avr2 cores lack.
            "mov R26, R18",     // move divisor to make room for quotient
            "mov R27, R19",
            "mov R30, R20",
            "mov R31, R21",
            "mov R18, R22",     // move dividend to output location (becomes quotient)
            "mov R19, R23",
            "mov R20, R24",
            "mov R21, R25",

            "ldi R22, 32",      // for each bit
            "mov R0, R22",
            "clr R22",          // remainder = 0
            "clr R23",
            "clr R24",
            "clr R25",

            "1:",
            "lsl R18",          //     shift the dividend MSb
            "rol R19",
            "rol R20",
            "rol R21",
            "rol R22",          //     into the remainder LSb
            "rol R23",
            "rol R24",
            "rol R25",

            "cp  R22, R26",     //     if remainder >= divisor
            "cpc R23, R27",
            "cpc R24, R30",
            "cpc R25, R31",
            "brlo 2f",
            "sub R22, R26",     //         remainder -= divisor
            "sbc R23, R27",
            "sbc R24, R30",
            "sbc R25, R31",
            "sbr R18, 1",       //         quotient |= 1
            "2:",

            "dec R0",           // end loop
            "brne 1b",
            "ret",
        );
    }
}

#[cfg(all(target_arch = "avr", target_feature = "tinyencoding"))]
intrinsics! {
    /// Returns `n / d` and `n % d` packed together.
    ///
    /// Ideally we'd use `-> (u32, u32)` or some kind of a packed struct, but
    /// both force a stack allocation, while our result has to be in R18:R26.
    pub extern "C" fn __udivmodsi4(n: u32, d: u32) -> u64 {
        let (div, rem) = u32_div_rem(n, d);

        ((rem as u64) << 32) | (div as u64)
    }
}

#[cfg(target_arch = "avr")]
intrinsics! {
    #[unsafe(naked)]
    pub unsafe extern "custom" fn __udivmodqi4() {
        // compute unsigned 8-bit `n / d` and `n % d`.
        //
        // Note: GCC implements a [non-standard calling convention](https://gcc.gnu.org/wiki/avr-gcc#Exceptions_to_the_Calling_Convention) for this function.
        // Inputs:
        //     R24: dividend
        //     R22: divisor
        // Outputs:
        //     R24: quotient  (dividend / divisor)
        //     R25: remainder (dividend % divisor)
        // Clobbers:
        //     R23: loop counter
        core::arch::naked_asm!(
            // This assembly routine implements the [long division](https://en.wikipedia.org/wiki/Division_algorithm#Long_division) algorithm.
            // Bits shift out of the dividend and into the quotient, so R24 is used for both.
            "clr R25",      // remainder = 0

            "ldi R23, 8",   // for each bit
            "1:",
            "lsl R24",      //     shift the dividend MSb
            "rol R25",      //     into the remainder LSb

            "cp  R25, R22", //     if remainder >= divisor
            "brlo 2f",
            "sub R25, R22", //         remainder -= divisor
            "sbr R24, 1",   //         quotient |= 1
            "2:",

            "dec R23",      // end loop
            "brne 1b",
            "ret",
        );
    }

    #[unsafe(naked)]
    pub unsafe extern "C" fn __udivmodhi4() {
        // compute unsigned 16-bit `n / d` and `n % d`.
        //
        // Note: GCC implements a [non-standard calling convention](https://gcc.gnu.org/wiki/avr-gcc#Exceptions_to_the_Calling_Convention) for this function.
        // Inputs:
        //     R24: dividend [low]
        //     R25: dividend [high]
        //     R22: divisor [low]
        //     R23: divisor [high]
        // Outputs:
        //     R22: quotient [low]  (dividend / divisor)
        //     R23: quotient [high]
        //     R24: remainder [low] (dividend % divisor)
        //     R25: remainder [high]
        // Clobbers:
        //     R21: loop counter
        //     R26: divisor [low]
        //     R27: divisor [high]
        core::arch::naked_asm!(
            // This assembly routine implements the [long division](https://en.wikipedia.org/wiki/Division_algorithm#Long_division) algorithm.
            // Bits shift out of the dividend and into the quotient, so R24+R25 are used for both.
            "mov R26, R22",     // move divisor to make room for quotient
            "mov R27, R23",
            "mov R22, R24",     // move dividend to output location (becomes quotient)
            "mov R23, R25",
            "clr R24",          // remainder = 0
            "clr R25",

            "ldi R21, 16",      // for each bit
            "1:",
            "lsl R22",          //     shift the dividend MSb
            "rol R23",
            "rol R24",          //     into the remainder LSb
            "rol R25",

            "cp  R24, R26",     //     if remainder >= divisor
            "cpc R25, R27",
            "brlo 2f",
            "sub R24, R26",     //         remainder -= divisor
            "sbc R25, R27",
            "sbr R22, 1",       //         quotient |= 1
            "2:",

            "dec R21",          // end loop
            "brne 1b",
            "ret",
        );
    }

}

intrinsics! {
    #[maybe_use_optimized_c_shim]
    /// Returns `n / d`
    pub extern "C" fn __udivdi3(n: u64, d: u64) -> u64 {
        u64_div_rem(n, d).0
    }

    #[maybe_use_optimized_c_shim]
    /// Returns `n % d`
    pub extern "C" fn __umoddi3(n: u64, d: u64) -> u64 {
        u64_div_rem(n, d).1
    }

    #[maybe_use_optimized_c_shim]
    /// Returns `n / d` and sets `*rem = n % d`
    pub extern "C" fn __udivmoddi4(n: u64, d: u64, rem: Option<&mut u64>) -> u64 {
        let quo_rem = u64_div_rem(n, d);
        if let Some(rem) = rem {
            *rem = quo_rem.1;
        }
        quo_rem.0
    }

    // Note: we use block configuration and not `if cfg!(...)`, because we need to entirely disable
    // the existence of `u128_div_rem` to get 32-bit SPARC to compile, see `u128_divide_sparc` docs.

    /// Returns `n / d`
    pub extern "C" fn __udivti3(n: u128, d: u128) -> u128 {
        #[cfg(not(any(target_arch = "sparc", target_arch = "sparc64")))] {
            u128_div_rem(n, d).0
        }
        #[cfg(any(target_arch = "sparc", target_arch = "sparc64"))] {
            u128_divide_sparc(n, d, &mut 0)
        }
    }

    /// Returns `n % d`
    pub extern "C" fn __umodti3(n: u128, d: u128) -> u128 {
        #[cfg(not(any(target_arch = "sparc", target_arch = "sparc64")))] {
            u128_div_rem(n, d).1
        }
        #[cfg(any(target_arch = "sparc", target_arch = "sparc64"))] {
            let mut rem = 0;
            u128_divide_sparc(n, d, &mut rem);
            rem
        }
    }

    /// Returns `n / d` and sets `*rem = n % d`
    pub extern "C" fn __udivmodti4(n: u128, d: u128, rem: Option<&mut u128>) -> u128 {
        #[cfg(not(any(target_arch = "sparc", target_arch = "sparc64")))] {
            let quo_rem = u128_div_rem(n, d);
            if let Some(rem) = rem {
                *rem = quo_rem.1;
            }
            quo_rem.0
        }
        #[cfg(any(target_arch = "sparc", target_arch = "sparc64"))] {
            let mut tmp = 0;
            let quo = u128_divide_sparc(n, d, &mut tmp);
            if let Some(rem) = rem {
                *rem = tmp;
            }
            quo
        }
    }
}
