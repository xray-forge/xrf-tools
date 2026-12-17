#![expect(
  unsafe_code,
  reason = "implements the renderer's unsafe window-host contract over AppKit views"
)]

use std::ffi::c_void;
use std::num::NonZeroIsize;
use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{ClassType, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSView, NSWindow, NSWindowOcclusionState, NSWindowOrderingMode};
use objc2_quartz_core::{CALayer, CAMetalLayer};
use xrf_renderer_contract::{RenderWindowHost, SurfaceTargetUnsafe};

define_class!(
  /// Layer-backed Metal view under the window's other views that viewports draw in. Backing keeps the layer's bounds in
  /// sync, and the view updates its scale to the window's backing scale as `MTKView` does.
  // SAFETY: `NSView` asks nothing of a subclass that overrides `makeBackingLayer` and `viewDidChangeBackingProperties`,
  // calling the latter's own first, and this one has no `Drop`.
  #[unsafe(super(NSView))]
  #[thread_kind = MainThreadOnly]
  #[name = "XrfRendererView"]
  struct RendererView;

  impl RendererView {
    #[unsafe(method_id(makeBackingLayer))]
    fn make_backing_layer(&self) -> Retained<CALayer> {
      Retained::into_super(CAMetalLayer::new())
    }

    #[unsafe(method(viewDidChangeBackingProperties))]
    fn view_did_change_backing_properties(&self) {
      // SAFETY: `NSView`'s own implementation, which takes nothing and answers nothing.
      let _: () = unsafe { msg_send![super(self), viewDidChangeBackingProperties] };

      self.follow_backing_scale();
    }
  }
);

impl RendererView {
  /// Sets the layer's scale to the window's backing scale, if the view is in a window.
  fn follow_backing_scale(&self) {
    if let (Some(layer), Some(window)) = (self.layer(), self.window()) {
      layer.setContentsScale(window.backingScaleFactor());
    }
  }
}

/// macOS window viewports draw into through the Metal layer of a view under the window's other views. A webview above
/// shows it through transparent pixels; the view is created on the main thread when a host attaches, since wgpu needs
/// that there.
pub(crate) struct MacosWindowHost {
  window: NonZeroIsize,
  view: NonZeroIsize,
  layer: NonZeroIsize,
  /// Whether its frames wait for the window's image before reading their cameras (`RenderWindowHost::is_low_latency`).
  is_low_latency: bool,
}

impl MacosWindowHost {
  /// Attaches to the `NSWindow` at `window`, placing the renderer view on first attach and finding it afterwards; its
  /// frames wait for its image first where `is_low_latency`.
  ///
  /// # Errors
  ///
  /// Returns an error off the main thread or for a window without a content view.
  pub(crate) fn attach(window: NonZeroIsize, is_low_latency: bool) -> Result<Self, String> {
    let marker: MainThreadMarker =
      MainThreadMarker::new().ok_or_else(|| "A native viewport attaches on the main thread only".to_string())?;
    // SAFETY: the handle names a live `NSWindow`, as `WindowHostBuilder`'s caller promised, read on the main thread,
    // which alone destroys it.
    let ns_window: &NSWindow = unsafe { &*(window.get() as *const NSWindow) };
    let content: Retained<NSView> = ns_window
      .contentView()
      .ok_or_else(|| "The window has no content view to draw under".to_string())?;
    let view: Retained<NSView> = Self::find_view(&content).unwrap_or_else(|| Self::insert_view(&content, marker));
    let layer: Retained<CALayer> = view
      .layer()
      .ok_or_else(|| "The renderer's view has no layer".to_string())?;

    Ok(Self {
      window,
      view: Self::get_handle(Retained::as_ptr(&view).cast()),
      // The view keeps it while it is in the window; its class makes every backing layer a Metal one.
      layer: Self::get_handle(Retained::as_ptr(&layer).cast()),
      is_low_latency,
    })
  }

  /// Returns the `NSWindow` that `view`, an `NSView`, is in, as `attach` takes it: window libraries hand out a
  /// window's content view rather than the window.
  ///
  /// # Errors
  ///
  /// Returns an error off the main thread, without reading the view, or for a view in no window.
  ///
  /// # Safety
  ///
  /// `view` names a live `NSView` of this process.
  pub(crate) unsafe fn find_window(view: NonNull<c_void>) -> Result<NonZeroIsize, String> {
    MainThreadMarker::new().ok_or_else(|| "A window's view is read on the main thread only".to_string())?;

    // SAFETY: the caller promised a live view, read on the main thread, which alone destroys it.
    let view: &NSView = unsafe { view.cast::<NSView>().as_ref() };
    let window: Retained<NSWindow> = view
      .window()
      .ok_or_else(|| "The view is in no window to draw in".to_string())?;

    Ok(Self::get_handle(Retained::as_ptr(&window).cast()))
  }

  fn find_view(content: &NSView) -> Option<Retained<NSView>> {
    content
      .subviews()
      .iter()
      .find(|view| view.isKindOfClass(RendererView::class()))
  }

  fn insert_view(content: &NSView, marker: MainThreadMarker) -> Retained<NSView> {
    // SAFETY: `initWithFrame:` is `NSView`'s designated initialiser, which the subclass inherits as it is.
    let view: Retained<RendererView> =
      unsafe { msg_send![RendererView::alloc(marker), initWithFrame: content.bounds()] };

    view.setWantsLayer(true);
    view
      .setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
    content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
    // The first placement need not count as a change of backing properties, so the scale is given now as well.
    view.follow_backing_scale();

    Retained::into_super(view)
  }

  fn get_handle(pointer: *const c_void) -> NonZeroIsize {
    NonZeroIsize::new(pointer as isize).expect("A retained object is never at null")
  }

  fn get_layer(&self) -> &CAMetalLayer {
    // SAFETY: the view holds the layer while it is in the window, which `RenderWindowHost`'s contract keeps alive.
    unsafe { &*(self.layer.get() as *const CAMetalLayer) }
  }
}

// SAFETY: the view is the window's for as long as the window lives and is never removed from it, and the host is made
// only through `WindowHostBuilder`, whose constructor has its caller promise the window lives until the render thread
// handled the detach of every viewport drawn into it.
unsafe impl RenderWindowHost for MacosWindowHost {
  fn get_key(&self) -> u64 {
    self.view.get() as u64
  }

  fn get_surface_target(&self) -> Option<SurfaceTargetUnsafe> {
    Some(SurfaceTargetUnsafe::CoreAnimationLayer(self.layer.get() as *mut c_void))
  }

  fn get_client_size(&self) -> (u32, u32) {
    // Core Animation lets any thread read a layer's geometry.
    let layer: &CAMetalLayer = self.get_layer();
    let size = layer.bounds().size;
    let scale: f64 = layer.contentsScale();

    (
      (size.width * scale).round().max(0.0) as u32,
      (size.height * scale).round().max(0.0) as u32,
    )
  }

  fn is_hidden(&self) -> bool {
    // SAFETY: the window outlives this host, as `RenderWindowHost`'s contract keeps it. AppKit documents its state for
    // the main thread; the occlusion bits are read off it here as wgpu's Metal surface reads them before acquiring each
    // drawable on the same thread (`wgpu-hal/src/metal/surface.rs`), so this read adds no access it does not make.
    let window: &NSWindow = unsafe { &*(self.window.get() as *const NSWindow) };

    !window.occlusionState().contains(NSWindowOcclusionState::Visible)
  }

  fn is_low_latency(&self) -> bool {
    self.is_low_latency
  }
}
