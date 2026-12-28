use framehop::Arch;
use framehop::aarch64::{ArchAarch64, UnwindRegsAarch64};
use framehop::x86_64::{ArchX86_64, UnwindRegsX86_64};
use minidump_unwind::FrameWalker;

/// Registers that an architecture's unwinding needs, moved between the stack walk and the unwinder.
pub(crate) trait UnwindRegisters: Arch {
  /// Reads the registers of the frame being left; `None` when one is unknown.
  fn read(walker: &(dyn FrameWalker + Send)) -> Option<Self::UnwindRegs>;

  /// Gives the caller's frame its registers.
  fn write(registers: &Self::UnwindRegs, walker: &mut (dyn FrameWalker + Send)) -> Option<()>;
}

impl UnwindRegisters for ArchX86_64 {
  fn read(walker: &(dyn FrameWalker + Send)) -> Option<UnwindRegsX86_64> {
    Some(UnwindRegsX86_64::new(
      walker.get_callee_register("rip")?,
      walker.get_callee_register("rsp")?,
      walker.get_callee_register("rbp")?,
    ))
  }

  fn write(registers: &UnwindRegsX86_64, walker: &mut (dyn FrameWalker + Send)) -> Option<()> {
    walker.set_cfa(registers.sp())?;
    walker.set_caller_register("rbp", registers.bp())
  }
}

impl UnwindRegisters for ArchAarch64 {
  fn read(walker: &(dyn FrameWalker + Send)) -> Option<UnwindRegsAarch64> {
    Some(UnwindRegsAarch64::new(
      walker.get_callee_register("lr")?,
      walker.get_callee_register("sp")?,
      walker.get_callee_register("fp")?,
    ))
  }

  fn write(registers: &UnwindRegsAarch64, walker: &mut (dyn FrameWalker + Send)) -> Option<()> {
    walker.set_cfa(registers.sp())?;
    walker.set_caller_register("lr", registers.lr())?;
    walker.set_caller_register("fp", registers.fp())
  }
}
