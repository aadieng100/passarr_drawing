use rand::Rng;
use raster:: Color;

fn random_color() -> Color {
    let mut rng = rand::thread_rng();
    Color::rgb(rng.gen_range(0..255), rng.gen_range(0..255), rng.gen_range(0..255))
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

pub trait Drawable {
    fn draw(&self, image: &mut dyn Displayable);
}

pub struct Point {
    x: i32,
    y: i32,
    
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Point {
            x: rng.gen_range(0..width),
            y: rng.gen_range(0..height),
        }
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut dyn Displayable) {
        image.display(self.x, self.y, random_color());
    }
}

pub struct Line {
    start: Point,
    end: Point,
}
impl Line {
    pub fn new(start: &Point, end: &Point) -> Self {
        Line {
            start: Point::new(start.x, start.y),
            end: Point::new(end.x, end.y),
        }
    }
    pub fn random(width: i32, height: i32) -> Self {
        Line::new(&Point::random(width, height), &Point::random(width, height))
    }
}
impl Drawable for Line {
    fn draw(&self, image: &mut dyn Displayable){
        let color = random_color();
        let (mut x0, mut y0) = (self.start.x, self.start.y);
        let (x1, y1) = (self.end.x, self.end.y);
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;
        loop {
            image.display(x0, y0, color.clone()); // Use color directly if it's Copy
            if x0 == x1 && y0 == y1 { break; }
            let e2 = err * 2;
            if e2 > -dy {
                err -= dy;
                x0 += sx;
            }
            if e2 < dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}
pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    pub fn random(width: i32, height: i32) -> Self {
        Rectangle {
            top_left: Point::random(width, height),
            bottom_right: Point::random(width, height),
        }
    }

    fn draw_line(&self, image: &mut dyn Displayable, start: &Point, end: &Point, line_color: Color) {
        let dx = (end.x - start.x).abs();
        let dy = -(end.y - start.y).abs();
        let sx = if start.x < end.x { 1 } else { -1 };
        let sy = if start.y < end.y { 1 } else { -1 };
        let mut err = dx + dy;
    
        let mut x = start.x;
        let mut y = start.y;
    
        loop {
            image.display(x, y, line_color.clone());
            
            if x == end.x && y == end.y { break; }
            
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut dyn Displayable) {
        let line_color = random_color();

        let bottom_left = Point::new(self.top_left.x, self.bottom_right.y);
        let top_right = Point::new(self.bottom_right.x, self.top_left.y);

        // Draw the four sides of the rectangle
        self.draw_line(image, &self.top_left, &top_right, line_color.clone());          // Top side
        self.draw_line(image, &top_right, &self.bottom_right, line_color.clone());      // Right side
        self.draw_line(image, &self.bottom_right, &bottom_left, line_color.clone());    // Bottom side
        self.draw_line(image, &bottom_left, &self.top_left, line_color.clone());        // Left side
    }
}


pub struct Triangle {
    pub point1: Point,
    pub point2: Point,
    pub point3: Point,
}

impl Triangle {
    pub fn new(point1: &Point, point2: &Point, point3: &Point) -> Self {
        Triangle {
            point1: Point::new(point1.x, point1.y),
            point2: Point::new(point2.x, point2.y),
            point3: Point::new(point3.x, point3.y),
        }
    }

    fn draw_line(&self, image: &mut dyn Displayable, start: &Point, end: &Point, line_color : Color) {
        let dx = (end.x - start.x).abs();
        let dy = -(end.y - start.y).abs();
        let sx = if start.x < end.x { 1 } else { -1 };
        let sy = if start.y < end.y { 1 } else { -1 };
        let mut err = dx + dy;

        let mut x = start.x;
        let mut y = start.y;

        loop {
            image.display(x, y, line_color.clone());
            
            if x == end.x && y == end.y { break; }
            
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }
}

impl Drawable for Triangle {
    fn draw(&self, image: &mut dyn Displayable) {
        let  line_color = random_color();
        self.draw_line(image, &self.point1, &self.point2, line_color.clone());
        self.draw_line(image, &self.point2, &self.point3, line_color.clone());
        self.draw_line(image, &self.point3, &self.point1, line_color.clone());
    }
}

pub struct Circle {
    pub center: Point,
    pub radius: i32,
}

impl Circle {
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Circle {
            center: Point::random(width, height),
            radius: rng.gen_range(10..100),
        }
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut dyn Displayable) {
        let color_circle = random_color();
        // Implement circle contour drawing logic
        for x in (self.center.x - self.radius)..=(self.center.x + self.radius) {
            for y in (self.center.y - self.radius)..=(self.center.y + self.radius) {
                let distance_squared = (x - self.center.x).pow(2) + (y - self.center.y).pow(2);
                let radius_squared = self.radius.pow(2);
                if distance_squared >= radius_squared - self.radius && distance_squared <= radius_squared + self.radius {
                    image.display(x, y, color_circle.clone());
                }
            }
        }
    }
}