pub type Number = u64;

pub const INITIAL_VALUE: Number = 0;
pub const MAXIMUM_VALUE: Number = 9999;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Operation {
    Append(Number),
    Multiply(Number),
    Divide(Number),
    Replace(Number, Number),
    Octal,
    Backspace,
}

impl Operation {
    /// Compute the result of applying this operation to the given value.
    pub fn apply(&self, input: Number) -> Number {
        match *self {
            Operation::Append(suffix) => {
                // Calculate the length of `suffix` when written in decimal.
                let shift = suffix.checked_ilog10().unwrap_or(0) + 1;
                input * (10 as Number).pow(shift) + suffix
            }
            Operation::Multiply(rhs) => {
                input * rhs
            }
            Operation::Divide(rhs) => {
                input / rhs
            }
            Operation::Replace(lhs, rhs) => {
                let from = lhs.to_string();
                let to = rhs.to_string();
                input.to_string().replace(&from, &to).parse().unwrap()
            }
            Operation::Octal => {
                format!("{input:o}").parse().unwrap()
            }
            Operation::Backspace => {
                input / 10
            }
        }
    }

    /// Compute the result as with `apply`, but enforcing the maximum value on the result.
    pub fn apply_truncated(&self, input: Number) -> Option<Number> {
        let result = self.apply(input);
        if result <= MAXIMUM_VALUE {
            Some(result)
        } else {
            None
        }
    }
}

impl std::str::FromStr for Operation {
    type Err = String;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('[').ok_or_else(|| String::from("Button should start with '['"))?;
        let input = input.strip_suffix(']').ok_or_else(|| String::from("Button should end with ']'"))?;

        // [oct] button
        if input == "oct" {
            return Ok(Operation::Octal);
        }

        // [bksp] button
        if input == "bksp" {
            return Ok(Operation::Backspace);
        }

        // [*A] button
        if let Some(suffix) = input.strip_prefix('*') {
            let number: Number = suffix.parse().map_err(|err| format!("Failed to parse operand of multiply operation: {err}"))?;
            return Ok(Operation::Multiply(number));
        }

        // [/A] button
        if let Some(suffix) = input.strip_prefix('/') {
            let number: Number = suffix.parse().map_err(|err| format!("Failed to parse operand of divide operation: {err}"))?;
            return Ok(Operation::Divide(number));
        }

        // [A->B] button
        if let Some((prefix, suffix)) = input.split_once("->") {
            let lhs: Number = prefix.parse().map_err(|err| format!("Failed to parse left-hand operand of replace operation: {err}"))?;
            let rhs: Number = suffix.parse().map_err(|err| format!("Failed to parse right-hand operand of replace operation: {err}"))?;
            return Ok(Operation::Replace(lhs, rhs));
        }

        // [A] button
        let value: Number = input.parse().map_err(|err| format!("Failed to parse operand of append operation: {err}"))?;
        return Ok(Operation::Append(value));
    }
}

impl std::fmt::Display for Operation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Operation::Append(suffix) => {
                write!(formatter, "[{suffix}]")
            }
            Operation::Multiply(rhs) => {
                write!(formatter, "[*{rhs}]")
            }
            Operation::Divide(rhs) => {
                write!(formatter, "[/{rhs}]")
            }
            Operation::Replace(lhs, rhs) => {
                write!(formatter, "[{lhs}->{rhs}]")
            }
            Operation::Octal => {
                write!(formatter, "[oct]")
            }
            Operation::Backspace => {
                write!(formatter, "[bksp]")
            }
        }
    }
}
