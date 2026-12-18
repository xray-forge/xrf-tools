//! Pins what a texture document answers for: the candidates one weighing really encoded, the pixels each reading
//! found, which a save writes back after another replaced them, and nothing else.

use std::path::{Path, PathBuf};

use xrf_dds::{
  DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, Quality, Rgba,
  RgbaImage,
};
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_editor_core::session::SessionId;
use xrf_job::{JobHandle, JobOutcome};
use xrf_material::fixtures::ThmFixture;
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};
use xrf_thm::ThmFormat;
use xrf_vfs::XrayRoots;

use crate::edit::{TextureContentSave, TextureDescriptorForm, TextureDescriptorSave, TextureSaver, TextureWrite};
use crate::encoding::{
  TextureComparison, TextureContent, TextureDocument, TextureEncodingComparison, TextureEncodingCurrent,
  TexturesCompareRequest, TexturesOpenDocumentRequest,
};
use crate::tests::fixtures::{editing_directory, encode_dds, file_source, read_descriptor, source_image, target};

/// A loose texture and its descriptor, opened as a document the way the editor opens one.
struct OpenTexture {
  texture: PathBuf,
  descriptor: PathBuf,
  document: TextureDocument,
}

impl OpenTexture {
  fn new(case: &str) -> Self {
    let root: PathBuf = editing_directory(case);
    let texture: PathBuf = root.join("ston_beton05.dds");
    let descriptor: PathBuf = root.join("ston_beton05.thm");

    xrf_fs::write(&texture, encode_dds(16)).expect("texture is writable");
    xrf_fs::write(&descriptor, ThmFixture::image().to_bytes()).expect("descriptor is writable");

    let document: TextureDocument = TextureDocument::open(
      &TexturesOpenDocumentRequest {
        session_id: SessionId::generate(),
        source: file_source(texture.clone()),
        roots: XrayRoots::default(),
      },
      &AssetMountState::new(),
    )
    .expect("document opens");

    Self {
      texture,
      descriptor,
      document,
    }
  }

  fn stamp(&self) -> Option<FileStamp> {
    FileStamp::read(&self.texture).expect("stamp is readable")
  }

  fn weigh(&self, read: Option<FileStamp>) -> Result<TextureEncodingComparison, String> {
    self.document.weigh(
      &JobHandle::inert(),
      &TexturesCompareRequest {
        document_id: SessionId::generate(),
        read,
        mip_filter: None,
        quality: TextureEncodingQuality::Fast,
      },
      DdsMipmaps::Disabled,
      &AssetMountState::new(),
    )
  }

  /// Saves the descriptor as it is on disk with the texture holding `content`, as the editor's save does.
  fn save(&self, content: TextureContent, has_alpha: bool) {
    let write: TextureWrite = self
      .document
      .require_write(
        &TextureContentSave {
          document_id: SessionId::generate(),
          content,
          expected: self.stamp(),
        },
        has_alpha,
      )
      .expect("the document holds the content");

    TextureSaver::save(
      &AssetMountState::new(),
      &JobHandle::inert(),
      &TextureDescriptorSave {
        target: target(&self.descriptor),
        form: TextureDescriptorForm::read(&read_descriptor(&self.descriptor)),
      },
      Some(write),
    )
    .expect("save succeeds");
  }

  fn descriptor_format(&self) -> Option<ThmFormat> {
    read_descriptor(&self.descriptor)
      .texture_param
      .map(|param| param.format)
  }
}

fn content(read: Option<FileStamp>, format: Option<TextureEncodingFormat>) -> TextureContent {
  TextureContent { read, format }
}

// The cut-out BC1 is encoded as a finished comparison's is, unless `is_cut_out` says the weighing stopped first.
fn comparison_of(
  image: &RgbaImage,
  candidates: &[DdsEncodeCandidate],
  is_cut_out: bool,
  spare: u64,
) -> TextureComparison {
  let chain: DdsMipChain = DdsMipChain::build(image.clone(), DdsMipmaps::Disabled).expect("chain");

  TextureComparison::new(
    None,
    TextureEncodingCurrent {
      label: String::from("RGBA8"),
      file_bytes: 0,
      gpu_bytes: 0,
      width: image.width(),
      height: image.height(),
      mipmap_levels: 1,
    },
    JobOutcome::Completed,
    candidates
      .iter()
      .map(|candidate| DdsEncodeAttempt::measure(&chain, *candidate, Quality::Fast).expect("encode"))
      .collect(),
    is_cut_out.then(|| {
      DdsEncoding::new(ImageFormat::BC1RgbaUnorm, Quality::Fast)
        .with_cut_out()
        .encode(&chain)
        .expect("encode")
    }),
    spare,
  )
}

#[test]
fn a_bc1_save_cuts_out_the_alpha_its_descriptor_says_means_something() {
  let fence: RgbaImage = RgbaImage::from_fn(16, 16, |x, _| Rgba([90, 90, 90, if x < 8 { 0 } else { u8::MAX }]));
  let held: TextureComparison = comparison_of(&fence, &[DdsEncodeCandidate::Bc1], true, u64::MAX);
  let alpha = |file: &DdsFile, x: u32| file.decode_rgba(0).expect("decodes").get_pixel(x, 0).0[3];

  // `tfADXT1`.
  let cut_out: &DdsFile = held
    .require_for_save(TextureEncodingFormat::Bc1, true)
    .expect("cut out");

  assert_eq!((alpha(cut_out, 2), alpha(cut_out, 12)), (0, u8::MAX));

  // `tfDXT1`: every texel is written opaque, as compared.
  let opaque: &DdsFile = held
    .require_for_save(TextureEncodingFormat::Bc1, false)
    .expect("opaque");

  assert_eq!(alpha(opaque, 2), u8::MAX);

  // A comparison stopped before its cut-out fails rather than write opaque texels.
  let stopped: TextureComparison = comparison_of(&fence, &[DdsEncodeCandidate::Bc1], false, u64::MAX);

  assert!(
    stopped
      .require_for_save(TextureEncodingFormat::Bc1, true)
      .is_err_and(|error| error.contains("cut-out BC1"))
  );
}

#[test]
fn a_comparison_answers_for_the_candidates_it_weighed_and_no_others() {
  let held: TextureComparison = comparison_of(
    &source_image(16),
    &[DdsEncodeCandidate::Bc3, DdsEncodeCandidate::Rgba8],
    true,
    u64::MAX,
  );

  assert!(held.get(TextureEncodingFormat::Bc3).is_some());
  assert!(
    held
      .require(TextureEncodingFormat::Bc7)
      .is_err_and(|error| error.contains("do not keep that one")),
    "expect a format never encoded to be named as absent rather than answered with another"
  );
}

#[test]
fn a_comparison_keeps_its_encodes_within_the_bytes_spared_the_largest_let_go_first() {
  let image: RgbaImage = source_image(16);
  let candidates: [DdsEncodeCandidate; 3] = [
    DdsEncodeCandidate::Bc1,
    DdsEncodeCandidate::Bc3,
    DdsEncodeCandidate::Rgba8,
  ];
  let whole: TextureComparison = comparison_of(&image, &candidates, true, u64::MAX);
  let rgba: u64 = whole.get(TextureEncodingFormat::Rgba8).expect("kept").get_data().len() as u64;
  // Room for all but the uncompressed encode, the largest.
  let spared: TextureComparison = comparison_of(&image, &candidates, true, whole.held_bytes() - rgba);
  let is_kept = |comparison: &TextureComparison, format: TextureEncodingFormat| {
    comparison
      .reports
      .iter()
      .find(|report| report.format == format)
      .expect("reported")
      .is_kept
  };

  assert!(whole.reports.iter().all(|report| report.is_kept));
  assert_eq!(
    spared.reports.len(),
    candidates.len(),
    "expect every candidate reported"
  );
  assert!(!is_kept(&spared, TextureEncodingFormat::Rgba8));
  assert!(spared.get(TextureEncodingFormat::Rgba8).is_none());
  assert!(is_kept(&spared, TextureEncodingFormat::Bc3) && is_kept(&spared, TextureEncodingFormat::Bc1));
  assert!(spared.require_for_save(TextureEncodingFormat::Bc1, true).is_ok());

  // Nothing spared keeps nothing, the cut-out BC1 going with the BC1.
  let none: TextureComparison = comparison_of(&image, &candidates, true, 0);

  assert_eq!(none.held_bytes(), 0);
  assert!(none.require_for_save(TextureEncodingFormat::Bc1, true).is_err());
}

#[test]
fn a_weighing_keeps_the_reading_it_weighed_and_reports_every_candidate() {
  let open: OpenTexture = OpenTexture::new("document_weigh");
  let read: Option<FileStamp> = open.stamp();
  let answer: TextureEncodingComparison = open.weigh(read).expect("weighs");

  assert_eq!(answer.read, read);
  assert!(
    answer.is_kept,
    "expect a small texture's pixels to be kept for a save to write back"
  );
  assert_eq!(answer.outcome, JobOutcome::Completed);
  assert_eq!(answer.candidates.len(), DdsEncodeCandidate::ALL.len());

  // Uncompressed is the one candidate that loses nothing, and it is the largest.
  let size = |format: TextureEncodingFormat| {
    answer
      .candidates
      .iter()
      .find(|candidate| candidate.format == format)
      .expect("reported")
  };

  assert_eq!(size(TextureEncodingFormat::Rgba8).psnr, None);
  assert!(size(TextureEncodingFormat::Bc3).psnr.is_some_and(|psnr| psnr > 0.0));
  assert!(size(TextureEncodingFormat::Rgba8).gpu_bytes > size(TextureEncodingFormat::Bc3).gpu_bytes);
}

#[test]
fn a_save_undone_past_writes_back_the_pixels_it_replaced() {
  // What undo past a save that re-encoded asks for: the texture as read, written from the bytes kept, not encoded
  // again from the encode that replaced them.
  let open: OpenTexture = OpenTexture::new("document_undo");
  let original: Vec<u8> = xrf_fs::read(&open.texture).expect("texture is readable");
  let read: Option<FileStamp> = open.stamp();

  open.weigh(read).expect("weighs");
  open.save(content(read, Some(TextureEncodingFormat::Bc3)), false);

  let encoded: Vec<u8> = xrf_fs::read(&open.texture).expect("readable");

  assert_ne!(encoded, original);
  assert_eq!(open.descriptor_format(), Some(ThmFormat::Dxt5));

  open.save(content(read, None), false);

  assert_eq!(
    xrf_fs::read(&open.texture).expect("readable"),
    original,
    "expect the pixels as read, byte for byte"
  );
  assert_eq!(
    open.descriptor_format(),
    Some(ThmFormat::Rgba),
    "expect the descriptor to name the format written back"
  );

  // Redone: the encode the weighing made, found again rather than made again.
  open.save(content(read, Some(TextureEncodingFormat::Bc3)), false);

  assert_eq!(xrf_fs::read(&open.texture).expect("readable"), encoded);
}

#[test]
fn a_reweighing_after_a_save_weighs_the_pixels_as_read_not_the_encode() {
  let open: OpenTexture = OpenTexture::new("document_reweigh");
  let read: Option<FileStamp> = open.stamp();
  let first: TextureEncodingComparison = open.weigh(read).expect("weighs");

  open.save(content(read, Some(TextureEncodingFormat::Bc1)), false);

  let again: TextureEncodingComparison = open.weigh(read).expect("weighs the kept reading");

  assert_eq!(again.read, read);
  assert_eq!(
    again.current, first.current,
    "expect the baseline to be the pixels as read"
  );
}

#[test]
fn a_bc1_write_names_the_format_its_own_alpha_flag_says() {
  // `tfDXT1` and `tfADXT1` are both BC1; only the descriptor's alpha flag tells them apart.
  let open: OpenTexture = OpenTexture::new("document_bc1");
  let read: Option<FileStamp> = open.stamp();

  open.weigh(read).expect("weighs");

  for (has_alpha, expected) in [(false, ThmFormat::Dxt1), (true, ThmFormat::Dxt1Alpha)] {
    let write: TextureWrite = open
      .document
      .require_write(
        &TextureContentSave {
          document_id: SessionId::generate(),
          content: content(read, Some(TextureEncodingFormat::Bc1)),
          expected: read,
        },
        has_alpha,
      )
      .expect("held");

    assert_eq!(write.descriptor_format, Some(expected));
  }
}

#[test]
fn a_reading_the_file_no_longer_holds_is_refused_unless_kept() {
  let open: OpenTexture = OpenTexture::new("document_moved");
  let read: Option<FileStamp> = open.stamp();

  // Another program writes the texture: the reading the page names is gone from disk and was never weighed.
  xrf_fs::write(&open.texture, encode_dds(8)).expect("texture is writable");

  assert!(
    open
      .weigh(read)
      .is_err_and(|error| error.contains("changed on disk since it was read")),
    "expect a reading the file no longer holds to be refused rather than weighed from other pixels"
  );
  assert!(
    open
      .document
      .draw(&content(read, None))
      .is_err_and(|error| error.contains("not kept")),
    "expect pixels never kept to be named as absent"
  );
}

#[test]
fn a_content_is_drawn_from_what_the_document_holds_of_its_own_reading() {
  let open: OpenTexture = OpenTexture::new("document_draw");
  let read: Option<FileStamp> = open.stamp();

  open.weigh(read).expect("weighs");

  assert!(!open.document.draw(&content(read, None)).expect("as read").is_empty());
  assert!(
    !open
      .document
      .draw(&content(read, Some(TextureEncodingFormat::Bc3)))
      .expect("weighed")
      .is_empty()
  );

  let other: Option<FileStamp> = read.map(|stamp| FileStamp {
    modified_ms: stamp.modified_ms + 1,
    ..stamp
  });

  assert!(
    open
      .document
      .draw(&content(other, Some(TextureEncodingFormat::Bc3)))
      .is_err_and(|error| error.contains("another reading")),
    "expect an encode of another reading to be refused rather than drawn from these"
  );
}

#[test]
fn a_document_writes_only_beside_the_descriptor_of_its_own_texture() {
  // Its pixels are of one texture; written beside another's descriptor they would replace that texture.
  let open: OpenTexture = OpenTexture::new("document_paired");

  assert_eq!(
    open.document.require_paired(&open.descriptor).expect("paired").texture,
    open.texture
  );
  assert!(
    open
      .document
      .require_paired(Path::new("D:/gamedata/textures/ston/ston_beton06.thm"))
      .is_err_and(|error| error.contains("whose descriptor is")),
    "expect another texture's descriptor to be refused rather than written beside these pixels"
  );
}
