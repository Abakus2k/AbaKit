//! The crate-root names of the new widgets.

pub use crate::widgets::avatar::{Avatar, AvatarSize, AvatarStack, ImageWithFallback};
pub use crate::widgets::badge::{Badge, BadgeKind, Badges};
pub use crate::widgets::button::{
    Button, ButtonKind, ButtonSize, Haspopup, IconButton, IconLinkButton, LinkButton,
};
pub use crate::widgets::card::{CardHead, Row, RowList, Tile, Tiles};
pub use crate::widgets::chips::{CheckChips, Chips, LinkChips, RadioChips, RemovableChips};
pub use crate::widgets::cover::{CoverShape, CoverTile, CoverTiles, KeyValueList};
pub use crate::widgets::daygroup::DayGroupList;
pub use crate::widgets::disclosure::Disclosure;
pub use crate::widgets::dock::{Dock, DockSide, FloatingButton};
pub use crate::widgets::empty::EmptyState;
pub use crate::widgets::filedrop::{FileButton, FileDrop, FilePicker, PickedFile};
pub use crate::widgets::menu::{
    ActionMenu, MenuAnchor, MenuControl, MenuItem, MenuList, MenuPlace, use_menu,
};
pub use crate::widgets::more::ScrollMore;
pub use crate::widgets::notice::{Notice, NoticeKind, NoticeSize};
pub use crate::widgets::progress::{Meter, ProgressBar};
pub use crate::widgets::radio::{RadioGroup, RadioOption};
pub use crate::widgets::rating::{Heart, StarRating, Stars};
pub use crate::widgets::slider::Slider;
pub use crate::widgets::table::{CellTone, Column, DataTable, SortDir};
pub use crate::widgets::tooltip::{Fact, FactList, TipPlace, Tooltip};
// 0.11.0: two fields side by side (the colour key is in `data.rs`).
pub use crate::widgets::card::FieldPair;
// 0.13.0: the head of a screen.
pub use crate::widgets::head::{PageBack, PageHead};
