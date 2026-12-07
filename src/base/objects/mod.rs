pub mod rectangle;
pub mod circle;

pub enum Shapes {
    Circle(circle::Circle),
    Rectangle(rectangle::Rectangle)
}


