use crate::model::ShapeKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActiveTool {
    Pen,
    Pencil,
    Highlighter,
    Eraser,
    Lasso,
    Shape(ShapeKind),
    Connector,
    Text,
    StickyNote,
    Equation,
    Laser,
    Hand,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EraserMode {
    Partial,
    WholeStroke,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResizeCorner {
    NorthWest,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    Rotation,
    LineStart,
    LineEnd,
    ConnectorStart,
    ConnectorEnd,
    ConnectorControl(usize),
    QuickDiagramDot(crate::model::ConnectionSite),
}
