use crate::model::{
    ColorData, ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject,
    MarkerKind, ShapeKind, ShapeLabel,
};
use uuid::Uuid;

/// Jenis diagram starter siap pakai untuk inisialisasi diagram cepat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagramStarterKind {
    Flowchart,
    MindMap,
    Architecture3Tier,
}

impl DiagramStarterKind {
    pub const ALL: [DiagramStarterKind; 3] = [
        DiagramStarterKind::Flowchart,
        DiagramStarterKind::MindMap,
        DiagramStarterKind::Architecture3Tier,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Flowchart => "Alur Kerja (Flowchart)",
            Self::MindMap => "Peta Pikiran (Mind Map)",
            Self::Architecture3Tier => "Arsitektur Sistem (3-Tier)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Flowchart => {
                "Start, proses data, percabangan keputusan, dan selesai terhubung panah"
            }
            Self::MindMap => {
                "Gagasan utama di pusat dengan 4 cabang topik terhubung konektor lengkung"
            }
            Self::Architecture3Tier => {
                "Presentation Tier, Application Logic, dan Data Storage terhubung"
            }
        }
    }

    pub fn title_tr(self, lang: crate::model::AppLanguage) -> &'static str {
        match (self, lang) {
            (Self::Flowchart, crate::model::AppLanguage::Indonesian) => "Alur Kerja (Flowchart)",
            (Self::Flowchart, crate::model::AppLanguage::English) => "Flowchart Workflow",
            (Self::MindMap, crate::model::AppLanguage::Indonesian) => "Peta Pikiran (Mind Map)",
            (Self::MindMap, crate::model::AppLanguage::English) => "Mind Map",
            (Self::Architecture3Tier, crate::model::AppLanguage::Indonesian) => {
                "Arsitektur Sistem (3-Tier)"
            }
            (Self::Architecture3Tier, crate::model::AppLanguage::English) => "3-Tier Architecture",
        }
    }

    pub fn description_tr(self, lang: crate::model::AppLanguage) -> &'static str {
        match lang {
            crate::model::AppLanguage::Indonesian => self.description(),
            crate::model::AppLanguage::English => match self {
                Self::Flowchart => "Start, process, decision branch, and end connected with arrows",
                Self::MindMap => "Central idea with 4 topic branches linked by curved connectors",
                Self::Architecture3Tier => {
                    "Connected Presentation Tier, Application Logic, and Data Storage"
                }
            },
        }
    }
}

/// Menghasilkan sekumpulan bentuk dan konektor terhubung siap pakai untuk diagram awal.
pub fn generate_diagram_starter(
    kind: DiagramStarterKind,
    page_width: f32,
    page_height: f32,
) -> Vec<DrawObject> {
    let mut objects = Vec::new();
    let cx = page_width * 0.5;

    let dark_navy = ColorData {
        r: 30,
        g: 45,
        b: 65,
        a: 255,
    };
    let conn_style = ConnectorStyle {
        stroke_color: ColorData {
            r: 45,
            g: 55,
            b: 72,
            a: 255,
        },
        stroke_width: 2.2,
        start_marker: MarkerKind::None,
        end_marker: MarkerKind::Arrow,
    };

    match kind {
        DiagramStarterKind::Flowchart => {
            let start_id = Uuid::new_v4().to_string();
            let proc_id = Uuid::new_v4().to_string();
            let dec_id = Uuid::new_v4().to_string();
            let end_id = Uuid::new_v4().to_string();

            // 1. Start Pill
            objects.push(DrawObject::Shape {
                id: start_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 75.0,
                y: 90.0,
                width: 150.0,
                height: 48.0,
                color: ColorData {
                    r: 40,
                    g: 167,
                    b: 69,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 40,
                    g: 167,
                    b: 69,
                    a: 45,
                }),
                rotation: 0.0,
                corner_radius: 24.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Mulai (Start)".to_string(),
                    font_size: 15.0,
                    color: dark_navy.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // 2. Process Rectangle
            objects.push(DrawObject::Shape {
                id: proc_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 85.0,
                y: 195.0,
                width: 170.0,
                height: 56.0,
                color: ColorData {
                    r: 0,
                    g: 114,
                    b: 206,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 0,
                    g: 114,
                    b: 206,
                    a: 40,
                }),
                rotation: 0.0,
                corner_radius: 6.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Proses Data Input".to_string(),
                    font_size: 15.0,
                    color: dark_navy.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // 3. Decision Diamond
            objects.push(DrawObject::Shape {
                id: dec_id.clone(),
                shape_type: ShapeKind::Diamond,
                x: cx - 80.0,
                y: 310.0,
                width: 160.0,
                height: 75.0,
                color: ColorData {
                    r: 220,
                    g: 130,
                    b: 0,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 255,
                    g: 193,
                    b: 7,
                    a: 45,
                }),
                rotation: 0.0,
                corner_radius: 0.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Valid?".to_string(),
                    font_size: 15.0,
                    color: dark_navy.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // 4. End Pill
            objects.push(DrawObject::Shape {
                id: end_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 75.0,
                y: 445.0,
                width: 150.0,
                height: 48.0,
                color: ColorData {
                    r: 220,
                    g: 53,
                    b: 69,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 220,
                    g: 53,
                    b: 69,
                    a: 45,
                }),
                rotation: 0.0,
                corner_radius: 24.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Selesai (End)".to_string(),
                    font_size: 15.0,
                    color: dark_navy,
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // Connectors
            objects.push(DrawObject::Connector {
                id: Uuid::new_v4().to_string(),
                start: ConnectorEnd::Attached {
                    shape_id: start_id,
                    site: ConnectionSite::Bottom,
                },
                end: ConnectorEnd::Attached {
                    shape_id: proc_id.clone(),
                    site: ConnectionSite::Top,
                },
                route: ConnectorRoute::Orthogonal,
                control_points: Vec::new(),
                style: conn_style.clone(),
                locked: false,
            });
            objects.push(DrawObject::Connector {
                id: Uuid::new_v4().to_string(),
                start: ConnectorEnd::Attached {
                    shape_id: proc_id,
                    site: ConnectionSite::Bottom,
                },
                end: ConnectorEnd::Attached {
                    shape_id: dec_id.clone(),
                    site: ConnectionSite::Top,
                },
                route: ConnectorRoute::Orthogonal,
                control_points: Vec::new(),
                style: conn_style.clone(),
                locked: false,
            });
            objects.push(DrawObject::Connector {
                id: Uuid::new_v4().to_string(),
                start: ConnectorEnd::Attached {
                    shape_id: dec_id,
                    site: ConnectionSite::Bottom,
                },
                end: ConnectorEnd::Attached {
                    shape_id: end_id,
                    site: ConnectionSite::Top,
                },
                route: ConnectorRoute::Orthogonal,
                control_points: Vec::new(),
                style: conn_style,
                locked: false,
            });
        }
        DiagramStarterKind::MindMap => {
            let cy = page_height * 0.45;
            let center_id = Uuid::new_v4().to_string();
            let b1_id = Uuid::new_v4().to_string();
            let b2_id = Uuid::new_v4().to_string();
            let b3_id = Uuid::new_v4().to_string();
            let b4_id = Uuid::new_v4().to_string();

            // Center Idea
            objects.push(DrawObject::Shape {
                id: center_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 80.0,
                y: cy - 35.0,
                width: 160.0,
                height: 70.0,
                color: ColorData {
                    r: 111,
                    g: 66,
                    b: 193,
                    a: 255,
                },
                stroke_width: 2.5,
                fill: Some(ColorData {
                    r: 111,
                    g: 66,
                    b: 193,
                    a: 45,
                }),
                rotation: 0.0,
                corner_radius: 16.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Gagasan Utama".to_string(),
                    font_size: 16.0,
                    color: dark_navy.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // 4 Branches
            let branches = [
                (
                    b1_id.clone(),
                    cx + 140.0,
                    cy - 110.0,
                    "Riset & Ide",
                    ColorData {
                        r: 0,
                        g: 114,
                        b: 206,
                        a: 255,
                    },
                    ConnectionSite::Left,
                    ConnectionSite::Right,
                ),
                (
                    b2_id.clone(),
                    cx + 140.0,
                    cy + 65.0,
                    "Pengembangan",
                    ColorData {
                        r: 40,
                        g: 167,
                        b: 69,
                        a: 255,
                    },
                    ConnectionSite::Left,
                    ConnectionSite::Right,
                ),
                (
                    b3_id.clone(),
                    cx - 260.0,
                    cy - 110.0,
                    "Desain & UI",
                    ColorData {
                        r: 253,
                        g: 126,
                        b: 20,
                        a: 255,
                    },
                    ConnectionSite::Right,
                    ConnectionSite::Left,
                ),
                (
                    b4_id.clone(),
                    cx - 260.0,
                    cy + 65.0,
                    "Peluncuran",
                    ColorData {
                        r: 220,
                        g: 53,
                        b: 69,
                        a: 255,
                    },
                    ConnectionSite::Right,
                    ConnectionSite::Left,
                ),
            ];

            for (bid, bx, by, text, col, target_site, source_site) in branches {
                let fill_col = ColorData {
                    r: col.r,
                    g: col.g,
                    b: col.b,
                    a: 35,
                };
                objects.push(DrawObject::Shape {
                    id: bid.clone(),
                    shape_type: ShapeKind::Rectangle,
                    x: bx,
                    y: by,
                    width: 125.0,
                    height: 46.0,
                    color: col,
                    stroke_width: 2.0,
                    fill: Some(fill_col),
                    rotation: 0.0,
                    corner_radius: 10.0,
                    label: Some(Box::new(ShapeLabel {
                        text: text.to_string(),
                        font_size: 14.0,
                        color: dark_navy.clone(),
                        alignment: crate::model::TextAlign::Center,
                        vertical_alignment: crate::model::VerticalAlign::Middle,
                    })),
                    locked: false,
                    curve_points: Vec::new(),
                });

                // Curved connector
                objects.push(DrawObject::Connector {
                    id: Uuid::new_v4().to_string(),
                    start: ConnectorEnd::Attached {
                        shape_id: center_id.clone(),
                        site: source_site,
                    },
                    end: ConnectorEnd::Attached {
                        shape_id: bid,
                        site: target_site,
                    },
                    route: ConnectorRoute::Curved,
                    control_points: Vec::new(),
                    style: conn_style.clone(),
                    locked: false,
                });
            }
        }
        DiagramStarterKind::Architecture3Tier => {
            let t1_id = Uuid::new_v4().to_string();
            let t2_id = Uuid::new_v4().to_string();
            let t3_id = Uuid::new_v4().to_string();

            // Tier 1: Client
            objects.push(DrawObject::Shape {
                id: t1_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 110.0,
                y: 95.0,
                width: 220.0,
                height: 65.0,
                color: ColorData {
                    r: 0,
                    g: 114,
                    b: 206,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 0,
                    g: 114,
                    b: 206,
                    a: 35,
                }),
                rotation: 0.0,
                corner_radius: 8.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Presentation Tier\n(Web & Mobile Apps)".to_string(),
                    font_size: 14.0,
                    color: dark_navy.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // Tier 2: Logic
            objects.push(DrawObject::Shape {
                id: t2_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 110.0,
                y: 235.0,
                width: 220.0,
                height: 65.0,
                color: ColorData {
                    r: 111,
                    g: 66,
                    b: 193,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 111,
                    g: 66,
                    b: 193,
                    a: 35,
                }),
                rotation: 0.0,
                corner_radius: 8.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Application Logic Tier\n(REST API & Microservices)".to_string(),
                    font_size: 14.0,
                    color: dark_navy.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            // Tier 3: Database
            objects.push(DrawObject::Shape {
                id: t3_id.clone(),
                shape_type: ShapeKind::Rectangle,
                x: cx - 110.0,
                y: 375.0,
                width: 220.0,
                height: 65.0,
                color: ColorData {
                    r: 40,
                    g: 167,
                    b: 69,
                    a: 255,
                },
                stroke_width: 2.0,
                fill: Some(ColorData {
                    r: 40,
                    g: 167,
                    b: 69,
                    a: 35,
                }),
                rotation: 0.0,
                corner_radius: 8.0,
                label: Some(Box::new(ShapeLabel {
                    text: "Data Storage Tier\n(PostgreSQL / Redis Cache)".to_string(),
                    font_size: 14.0,
                    color: dark_navy,
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                })),
                locked: false,
                curve_points: Vec::new(),
            });

            let mut bi_conn_style = conn_style;
            bi_conn_style.start_marker = MarkerKind::Arrow;
            bi_conn_style.end_marker = MarkerKind::Arrow;

            objects.push(DrawObject::Connector {
                id: Uuid::new_v4().to_string(),
                start: ConnectorEnd::Attached {
                    shape_id: t1_id,
                    site: ConnectionSite::Bottom,
                },
                end: ConnectorEnd::Attached {
                    shape_id: t2_id.clone(),
                    site: ConnectionSite::Top,
                },
                route: ConnectorRoute::Orthogonal,
                control_points: Vec::new(),
                style: bi_conn_style.clone(),
                locked: false,
            });
            objects.push(DrawObject::Connector {
                id: Uuid::new_v4().to_string(),
                start: ConnectorEnd::Attached {
                    shape_id: t2_id,
                    site: ConnectionSite::Bottom,
                },
                end: ConnectorEnd::Attached {
                    shape_id: t3_id,
                    site: ConnectionSite::Top,
                },
                route: ConnectorRoute::Orthogonal,
                control_points: Vec::new(),
                style: bi_conn_style,
                locked: false,
            });
        }
    }

    objects
}
