//! Map tiles under a plan view (0.10.0): places on the earth as latitude and longitude, metres
//! around an origin, and which raster tiles of a web map lie where in a square plot.
//!
//! A tile is placed by the latitude and longitude of its corners in the plot's own metres, so the
//! map and what is drawn over it agree however far from the origin it is, and neighbours share an
//! edge. The tiles come from the page's own server: an address of another one draws nothing.

use std::f64::consts::PI;

/// The side of a tile in px at its own size.
const TILE_PX: f64 = 256.0;
/// More tiles than this are never asked for at once.
const MOST_TILES: usize = 64;
/// Where a web map ends in the north and the south.
const LAST_LAT: f64 = 85.05;

/// A place on the earth, in degrees: north and east are positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
}

impl GeoPoint {
    pub const fn new(lat: f64, lon: f64) -> GeoPoint {
        GeoPoint { lat, lon }
    }

    /// Whether it is a place at all.
    pub fn is_valid(self) -> bool {
        (-90.0..=90.0).contains(&self.lat) && (-180.0..=180.0).contains(&self.lon)
    }

    /// How many metres a degree of latitude and of longitude are here (the WGS 84 ellipsoid).
    fn metres_per_degree(self) -> (f64, f64) {
        let phi = self.lat.to_radians();
        (
            111_132.92 - 559.82 * (2.0 * phi).cos() + 1.175 * (4.0 * phi).cos(),
            111_412.84 * phi.cos() - 93.5 * (3.0 * phi).cos(),
        )
    }

    /// Metres east and north of `origin`: what a `GroundTrack` draws. Good to a metre within some
    /// ten kilometres.
    pub fn metres_from(self, origin: GeoPoint) -> (f64, f64) {
        let (north, east) = origin.metres_per_degree();
        (
            (self.lon - origin.lon) * east,
            (self.lat - origin.lat) * north,
        )
    }

    /// The place so many metres east and north of this one.
    pub fn moved(self, east: f64, north: f64) -> GeoPoint {
        let (per_lat, per_lon) = self.metres_per_degree();
        GeoPoint {
            lat: self.lat + north / per_lat,
            lon: self.lon + east / per_lon,
        }
    }
}

/// Raster tiles under a plan view, from the app's own server.
#[derive(Debug, Clone, PartialEq)]
pub struct TileLayer {
    /// The path of a tile with `{z}`, `{x}` and `{y}` in it.
    pub url: String,
    /// Where the plot's origin is.
    pub origin: GeoPoint,
    /// Whose data it is ("© OpenStreetMap contributors"): always shown under the map.
    pub credit: String,
    /// Where the credit links to.
    pub credit_href: Option<String>,
    /// The zoom levels the server has.
    pub levels: (u8, u8),
}

impl TileLayer {
    /// Tiles at `url` (`/tiles/{z}/{x}/{y}.png`) around `origin`, with the levels 0 to 19.
    pub fn new(url: impl Into<String>, origin: GeoPoint, credit: impl Into<String>) -> TileLayer {
        TileLayer {
            url: url.into(),
            origin,
            credit: credit.into(),
            credit_href: None,
            levels: (0, 19),
        }
    }

    /// The page the credit links to (many licences ask for one).
    pub fn credit_href(mut self, href: impl Into<String>) -> TileLayer {
        self.credit_href = Some(href.into());
        self
    }

    /// The first and the last zoom level the server has; a plot between or beyond them shows the
    /// nearest, larger or smaller.
    pub fn levels(mut self, first: u8, last: u8) -> TileLayer {
        self.levels = (first.min(last).min(22), last.max(first).min(22));
        self
    }

    /// Whether the tiles are the page's own server's: a path, no address with a host.
    pub fn is_own(&self) -> bool {
        // A browser reads a backslash as a slash and drops tabs and line breaks.
        !self.url.starts_with("//")
            && !self
                .url
                .contains(|c: char| c == ':' || c == '\\' || c.is_control())
    }

    fn address(&self, z: u8, x: i64, y: i64) -> String {
        self.url
            .replace("{z}", &z.to_string())
            .replace("{x}", &x.to_string())
            .replace("{y}", &y.to_string())
    }
}

/// One tile as it is drawn: whole px, so there is no seam between two.
#[derive(Debug, Clone, PartialEq)]
pub struct MapTile {
    pub z: u8,
    pub x: i64,
    pub y: i64,
    pub url: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// The column of a longitude at a level, with its fraction.
fn column(lon: f64, across: f64) -> f64 {
    (lon + 180.0) / 360.0 * across
}

/// The row of a latitude at a level, with its fraction, from the north.
fn row(lat: f64, across: f64) -> f64 {
    let lat = lat.clamp(-LAST_LAT, LAST_LAT).to_radians();
    (1.0 - lat.tan().asinh() / PI) / 2.0 * across
}

fn lat_of_row(y: f64, across: f64) -> f64 {
    (PI * (1.0 - 2.0 * y / across)).sinh().atan().to_degrees()
}

/// The tiles of a square plot `size` px wide that shows `span` metres around `middle` (metres
/// east and north of the layer's origin).
pub fn tiles(layer: &TileLayer, middle: (f64, f64), span: f64, size: f64) -> Vec<MapTile> {
    let origin = layer.origin;
    let sound = span.is_finite() && span > 0.0 && middle.0.is_finite() && middle.1.is_finite();
    if !layer.is_own() || !origin.is_valid() || origin.lat.abs() > LAST_LAT || !sound {
        return Vec::new();
    }
    let scale = size / span;
    let (per_lat, per_lon) = origin.metres_per_degree();
    // The level whose tiles are nearest to their own size.
    let level = (360.0 * per_lon * scale / TILE_PX).log2().round();
    let z = level.clamp(f64::from(layer.levels.0), f64::from(layer.levels.1)) as u8;
    let across = f64::from(1_u32 << z);

    let half = span / 2.0;
    let west = origin.lon + (middle.0 - half) / per_lon;
    let east = origin.lon + (middle.0 + half) / per_lon;
    let north = origin.lat + (middle.1 + half) / per_lat;
    let south = origin.lat + (middle.1 - half) / per_lat;
    let columns = column(west, across).floor() as i64..=column(east, across).floor() as i64;
    let last = across as i64 - 1;
    let rows = (row(north, across).floor() as i64).max(0)..=(row(south, across) as i64).min(last);
    let many = |r: &std::ops::RangeInclusive<i64>| (r.end() - r.start() + 1).max(0) as usize;
    if many(&columns).saturating_mul(many(&rows)) > MOST_TILES {
        return Vec::new();
    }

    let left = |x: i64| {
        let lon = x as f64 / across * 360.0 - 180.0;
        (size / 2.0 + ((lon - origin.lon) * per_lon - middle.0) * scale).round()
    };
    let top = |y: i64| {
        let lat = lat_of_row(y as f64, across);
        (size / 2.0 - ((lat - origin.lat) * per_lat - middle.1) * scale).round()
    };
    let mut out = Vec::new();
    for y in rows {
        for x in columns.clone() {
            // The map goes on beyond the date line.
            let own = x.rem_euclid(last + 1);
            out.push(MapTile {
                z,
                x,
                y,
                url: layer.address(z, own, y),
                left: left(x),
                top: top(y),
                width: left(x + 1) - left(x),
                height: top(y + 1) - top(y),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: GeoPoint = GeoPoint::new(48.0, 11.0);

    fn layer() -> TileLayer {
        TileLayer::new("/tiles/{z}/{x}/{y}.png", ORIGIN, "Data: example")
    }

    #[test]
    fn metres_and_degrees_go_both_ways() {
        let place = ORIGIN.moved(1200.0, -800.0);
        let (east, north) = place.metres_from(ORIGIN);
        assert!((east - 1200.0).abs() < 1e-6 && (north + 800.0).abs() < 1e-6);
        // A degree of latitude is about 111.2 km, one of longitude at 48 degrees about 74.6 km.
        let (east, north) = GeoPoint::new(49.0, 12.0).metres_from(ORIGIN);
        assert!((north - 111_200.0).abs() < 100.0, "{north}");
        assert!((east - 74_630.0).abs() < 100.0, "{east}");
        assert!(!GeoPoint::new(f64::NAN, 0.0).is_valid() && !GeoPoint::new(91.0, 0.0).is_valid());
    }

    #[test]
    fn a_place_lies_on_its_tile_where_the_map_has_it() {
        let size = 400.0;
        for (span, middle) in [
            (100.0, (0.0, 0.0)),
            (3000.0, (800.0, -500.0)),
            (40_000.0, (0.0, 9000.0)),
        ] {
            let tiles = tiles(&layer(), middle, span, size);
            let place = ORIGIN.moved(middle.0 + span * 0.31, middle.1 - span * 0.22);
            let across = f64::from(1_u32 << tiles[0].z);
            let (x, y) = (column(place.lon, across), row(place.lat, across));
            let on = tiles
                .iter()
                .find(|t| t.x == x.floor() as i64 && t.y == y.floor() as i64)
                .expect("its tile is there");
            let px = on.left + (x - x.floor()) * on.width;
            let py = on.top + (y - y.floor()) * on.height;
            assert!(
                (px - (size / 2.0 + 0.31 * size)).abs() < 1.5,
                "{span}: {px}"
            );
            assert!(
                (py - (size / 2.0 + 0.22 * size)).abs() < 1.5,
                "{span}: {py}"
            );
        }
    }

    #[test]
    fn the_tiles_cover_the_plot_without_a_seam_near_their_own_size() {
        for span in [50.0, 333.0, 2500.0, 90_000.0] {
            let tiles = tiles(&layer(), (10.0, 20.0), span, 320.0);
            assert!((1..=16).contains(&tiles.len()), "{span}: {}", tiles.len());
            let low = |f: fn(&MapTile) -> f64| tiles.iter().map(f).fold(f64::INFINITY, f64::min);
            let high = |f: fn(&MapTile) -> f64| tiles.iter().map(f).fold(0.0, f64::max);
            assert!(low(|t| t.left) <= 0.0 && low(|t| t.top) <= 0.0);
            assert!(high(|t| t.left + t.width) >= 320.0 && high(|t| t.top + t.height) >= 320.0);
            for t in &tiles {
                if t.z < 19 {
                    assert!((180.0..=364.0).contains(&t.width), "{span}: {}", t.width);
                }
                let next = tiles.iter().find(|o| o.x == t.x + 1 && o.y == t.y);
                assert!(next.is_none_or(|o| o.left == t.left + t.width));
            }
        }
    }

    #[test]
    fn a_level_the_server_lacks_is_the_nearest_it_has_and_never_a_flood() {
        let few = layer().levels(3, 14);
        let near = tiles(&few, (0.0, 0.0), 50.0, 320.0);
        assert!(near.iter().all(|t| t.z == 14) && !near.is_empty());
        let only_deep = layer().levels(18, 18);
        assert!(tiles(&only_deep, (0.0, 0.0), 50_000.0, 320.0).is_empty());
    }

    #[test]
    fn an_address_is_filled_in_and_another_servers_draws_nothing() {
        let tile = &tiles(&layer(), (0.0, 0.0), 1000.0, 320.0)[0];
        assert_eq!(
            tile.url,
            format!("/tiles/{}/{}/{}.png", tile.z, tile.x, tile.y)
        );
        for url in [
            "https://tiles.example/{z}/{x}/{y}.png",
            "//tiles.example/{z}/{x}/{y}.png",
            "/\\tiles.example/{z}/{x}/{y}.png",
            "data:image/png,{z}",
        ] {
            let other = TileLayer::new(url, ORIGIN, "x");
            assert!(tiles(&other, (0.0, 0.0), 1000.0, 320.0).is_empty(), "{url}");
        }
    }

    #[test]
    fn the_map_goes_on_over_the_date_line_and_ends_near_the_poles() {
        let at = TileLayer {
            origin: GeoPoint::new(0.0, 179.999),
            ..layer()
        };
        let tiles = tiles(&at, (0.0, 0.0), 2000.0, 320.0);
        let last = (1_i64 << tiles[0].z) - 1;
        assert!(tiles.iter().any(|t| t.url.contains("/0/")));
        assert!(tiles.iter().any(|t| t.url.contains(&format!("/{last}/"))));
        let pole = TileLayer {
            origin: GeoPoint::new(89.0, 0.0),
            ..layer()
        };
        assert!(super::tiles(&pole, (0.0, 0.0), 2000.0, 320.0).is_empty());
    }
}
