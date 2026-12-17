#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Point2<T> {
    pub x: T,
    pub y: T,
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Vector2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point2<T> {
    pub const fn new(x: T, y: T) -> Point2<T> {
        Point2 { x, y }
    }

    pub const fn xy(self) -> Point2<T> {
        self
    }

    pub fn yx(self) -> Point2<T> {
        Point2 { x: self.y, y: self.x }
    }
}

impl<T> Vector2<T> {
    pub const fn new(x: T, y: T) -> Vector2<T> {
        Vector2 { x, y }
    }

    pub const fn xy(self) -> Vector2<T> {
        self
    }

    pub fn yx(self) -> Vector2<T> {
        Vector2 { x: self.y, y: self.x }
    }
}

impl<T: std::ops::Neg<Output = T>> std::ops::Neg for Vector2<T> {
    type Output = Vector2<T::Output>;

    fn neg(self) -> Self::Output {
        Vector2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl<T: Default> Point2<T> {
    pub fn origin() -> Point2<T> {
        Default::default()
    }
}

impl<T: Default> Vector2<T> {
    pub fn zero() -> Vector2<T> {
        Default::default()
    }
}

impl<S, T: std::ops::Add<S>> std::ops::Add<Vector2<S>> for Point2<T> {
    type Output = Point2<T::Output>;

    fn add(self, rhs: Vector2<S>) -> Self::Output {
        Point2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<S, T: std::ops::Add<S>> std::ops::Add<Point2<S>> for Vector2<T> {
    type Output = Point2<T::Output>;

    fn add(self, rhs: Point2<S>) -> Self::Output {
        Point2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<S, T: std::ops::Sub<S>> std::ops::Sub<Vector2<S>> for Point2<T> {
    type Output = Point2<T::Output>;

    fn sub(self, rhs: Vector2<S>) -> Self::Output {
        Point2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<S, T: std::ops::Sub<S>> std::ops::Sub<Point2<S>> for Point2<T> {
    type Output = Vector2<T::Output>;

    fn sub(self, rhs: Point2<S>) -> Self::Output {
        Vector2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<S, T: std::ops::Sub<S>> std::ops::Sub<Vector2<S>> for Vector2<T> {
    type Output = Vector2<T::Output>;

    fn sub(self, rhs: Vector2<S>) -> Self::Output {
        Vector2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<S, T: std::ops::AddAssign<S>> std::ops::AddAssign<Vector2<S>> for Point2<T> {
    fn add_assign(&mut self, rhs: Vector2<S>) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<S, T: std::ops::SubAssign<S>> std::ops::SubAssign<Vector2<S>> for Point2<T> {
    fn sub_assign(&mut self, rhs: Vector2<S>) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<S, T: std::ops::AddAssign<S>> std::ops::AddAssign<Vector2<S>> for Vector2<T> {
    fn add_assign(&mut self, rhs: Vector2<S>) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<S, T: std::ops::SubAssign<S>> std::ops::SubAssign<Vector2<S>> for Vector2<T> {
    fn sub_assign(&mut self, rhs: Vector2<S>) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<S: Copy, T: std::ops::Mul<S>> std::ops::Mul<S> for Vector2<T> {
    type Output = Vector2<T::Output>;

    fn mul(self, rhs: S) -> Self::Output {
        Vector2 {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl<S: Copy, T: std::ops::Div<S>> std::ops::Div<S> for Vector2<T> {
    type Output = Vector2<T::Output>;

    fn div(self, rhs: S) -> Self::Output {
        Vector2 {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl<S: Copy, T: std::ops::Rem<S>> std::ops::Rem<S> for Vector2<T> {
    type Output = Vector2<T::Output>;

    fn rem(self, rhs: S) -> Self::Output {
        Vector2 {
            x: self.x % rhs,
            y: self.y % rhs,
        }
    }
}

impl<S: Copy, T: std::ops::MulAssign<S>> std::ops::MulAssign<S> for Vector2<T> {
    fn mul_assign(&mut self, rhs: S) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl<S: Copy, T: std::ops::DivAssign<S>> std::ops::DivAssign<S> for Vector2<T> {
    fn div_assign(&mut self, rhs: S) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl<S: Copy, T: std::ops::RemAssign<S>> std::ops::RemAssign<S> for Vector2<T> {
    fn rem_assign(&mut self, rhs: S) {
        self.x %= rhs;
        self.y %= rhs;
    }
}

impl<T: std::ops::Neg<Output = T>> Vector2<T> {
    /// Rotates the given vector by 90 degress clockwise.
    ///
    /// Note that the clockwise direction is assuming the X-axis points right and the Y-axis points
    /// down, as is the typical coordinate system on computer screens. In the standard mathematical
    /// coordinate system, where the Y-axis points up, this would be considered a counter-clockwise
    /// rotation.
    pub fn rotate_cw(self) -> Vector2<T> {
        Vector2 {
            x: -self.y,
            y: self.x,
        }
    }
}
