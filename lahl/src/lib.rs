#![doc = include_str!("../README.md")]

// pub mod collections;
pub mod extras;
pub mod help;

// pub use collections::Bucket;

pub use lahl_derive::FromArgs;

pub enum ArgumentsSource {
	Env(std::env::Args),
	Dyn(Box<dyn Iterator<Item = String>>),
}

impl Iterator for ArgumentsSource {
	type Item = String;

	fn next(&mut self) -> Option<Self::Item> {
		match self {
			Self::Env(args) => args.next(),
			Self::Dyn(args) => args.next(),
		}
	}
}

pub struct Arguments {
	source: ArgumentsSource,
	front: Option<String>,
	#[allow(unused)]
	origin: Option<String>,
	/// When encountered an unknown value or `--help`. At the end if excess: print this as an unknown ?
	pub location: Option<Parameter<'static>>,
}

#[derive(Debug)]
pub enum ValueOrHelp {
	Value(String),
	Help,
}

impl Arguments {
	// TODO cfg
	pub fn args() -> Self {
		let mut args = std::env::args();
		let origin = args.next();
		let front = args.next();
		Self { source: ArgumentsSource::Env(args), origin, front, location: None }
	}

	pub fn next(&mut self) -> Option<ValueOrHelp> {
		let arg = std::mem::replace(&mut self.front, self.source.next())?;
		Some(if arg == "--help" { ValueOrHelp::Help } else { ValueOrHelp::Value(arg) })
	}

	pub fn next_is_not(&mut self, value: &str) -> bool {
		!self.next_is(value)
	}

	pub fn next_is(&mut self, value: &str) -> bool {
		if let Some(ref front) = self.front { value == front } else { false }
	}

	pub fn is_empty(&self) -> bool {
		self.front.is_none()
	}

	// pub fn is_still_incoming(&mut self) -> bool {
	// 	if self.holding.is_some() {
	// 		false
	// 	} else if let Some(next) = self.source.next() {
	// 		self.holding = Some(next);
	// 		true
	// 	} else {
	// 		false
	// 	}
	// }

	pub fn next_arg<T: FromArgs>(&mut self) -> Result<String, BaseError> {
		match self.next() {
			Some(ValueOrHelp::Value(value)) => Ok(value),
			Some(ValueOrHelp::Help) => {
				self.location = Some(T::information());
				Err(BaseError::Help)
			}
			None => {
				self.location = Some(T::information());
				Err(BaseError::MissingValue)
			}
		}
	}

	// pub fn next_key<T: FromArgs>(&mut self) -> Option<ValueOrHelp> {
	// 	if let Some(front) = self.front.take() {
	// 		if front == "--help" {
	// 			self.front = self.source.next();
	// 			Some(ValueOrHelp::Help)
	// 		} else if let Some((key, rest)) = front.split_once('=') {
	// 			self.front = Some(rest.to_owned());
	// 			Some(ValueOrHelp::Value(key.to_owned()))
	// 		} else {
	// 			self.front = self.source.next();
	// 			Some(ValueOrHelp::Value(front))
	// 		}
	// 	} else {
	// 		None
	// 	}
	// }

	/// Does not advance. TODO what about `--help`
	pub fn key(&self) -> Option<&str> {
		if let Some(ref front) = self.front {
			if front == "--help" {
				// TODO
				dbg!("TODO --help");
				Some("help")
			} else if let Some((key, _)) = front.split_once('=') {
				Some(key)
			} else {
				Some(front)
			}
		} else {
			None
		}
	}

	pub fn eat_key(&mut self) {
		let front = self.front.take().unwrap();
		if !front.starts_with("-") {
			eprintln!("err, ate {front}");
		}
		if let Some((_key, value)) = front.split_once('=') {
			self.front = Some(value.to_owned());
		} else {
			self.front = self.source.next();
		}
	}
}

// Helpers from macro generation. TODO can we merge some of these
#[doc(hidden)]
pub fn eat_unknown<T: FromArgs>(
	existing: &mut Option<T>,
	args: &mut Arguments,
) -> Result<(), BaseError> {
	if let Some("--") = args.key() {
		args.eat_key();
	}

	if let Some(value) = existing {
		FromArgs::append(value, args)
	} else {
		*existing = Some(FromArgs::from_args_instep(args)?);
		Ok(())
	}
}

#[doc(hidden)]
pub fn eat_key_set<T: FromArgs>(
	existing: &mut Option<T>,
	args: &mut Arguments,
) -> Result<(), BaseError> {
	args.eat_key();
	if let Some(value) = existing {
		FromArgs::append(value, args)
	} else {
		*existing = Some(FromArgs::from_args_instep(args)?);
		Ok(())
	}
}

#[doc(hidden)]
pub fn eat_key_set_forever<T: FromArgs>(
	existing: &mut Option<T>,
	args: &mut Arguments,
) -> Result<(), BaseError> {
	// https://doc.rust-lang.org/stable/std/option/enum.Option.html#method.get_or_try_insert_with
	eat_key_set(existing, args)?;
	let value = existing.as_mut().unwrap();
	while !args.is_empty() {
		value.append(args)?;
	}
	Ok(())
}

// TODO args (for error) + default
#[doc(hidden)]
pub fn elided<T: FromArgs>(existing: Option<T>) -> Result<T, BaseError> {
	if let Some(value) = existing { Ok(value) } else { FromArgs::elided() }
}

/// Also for named fields
#[derive(Debug, PartialEq)]
pub struct Branch<'a> {
	pub key: &'a str,
	pub aliases: Vec<&'a str>,
	pub description: &'a str,
	pub result: Parameter<'a>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct NameDescription<'a> {
	pub name: &'a str,
	pub description: &'a str,
}

#[derive(Debug, PartialEq)]
pub enum Parameter<'a> {
	Group {
		name: Option<NameDescription<'a>>,
		unnamed: Vec<Parameter<'a>>,
		named: Vec<Branch<'a>>,
	},
	Switch {
		name: Option<NameDescription<'a>>,
		branches: Vec<Branch<'a>>,
	},
	Leaf {
		name: Option<NameDescription<'a>>,
		optional: bool,
	},
	// TODO merge with leaf
	/// For bucket.
	Multiple,
	/// From unit structs etc
	Unit,
}

impl<'a> Parameter<'a> {
	pub fn get_name(&self) -> Option<NameDescription<'a>> {
		match self {
			Parameter::Group { name, .. }
			| Parameter::Switch { name, .. }
			| Parameter::Leaf { name, .. } => name.clone(),
			_ => None,
		}
	}
}

pub trait FromArgs: Sized {
	// Printable information about this and how to form.
	fn information() -> Parameter<'static>;

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError>;

	fn from_env_args() -> Result<Self, Error> {
		Self::from_args(Arguments::args())
	}

	/// For testing
	fn from_vec(vec: Vec<&'static str>) -> Result<Self, Error> {
		let mut iter = vec.into_iter().map(str::to_owned);
		Self::from_args(Arguments {
			front: iter.next(),
			origin: None,
			source: ArgumentsSource::Dyn(Box::new(iter)),
			location: None,
		})
	}

	/// For testing
	fn from_iterator(mut iter: impl Iterator<Item = String> + 'static) -> Result<Self, Error> {
		Self::from_args(Arguments {
			front: iter.next(),
			origin: None,
			source: ArgumentsSource::Dyn(Box::new(iter)),
			location: None,
		})
	}

	fn from_args(mut args: Arguments) -> Result<Self, Error> {
		fn inner<T: FromArgs>(args: &mut Arguments) -> Result<T, BaseError> {
			let mut value = T::from_args_instep(args)?;
			// TODO this might loop. relying on an error below
			while !args.is_empty() {
				value.append(args)?;
			}
			Ok(value)
		}
		match inner::<Self>(&mut args) {
			Ok(value) => {
				match args.next() {
					Some(ValueOrHelp::Value(excess)) => {
						// TODO could be self?
						Err(Error { base: BaseError::Excess(excess), location: args.location })
					}
					Some(ValueOrHelp::Help) => {
						Err(Error { base: BaseError::Help, location: args.location })
					}
					None => Ok(value),
				}
			}
			Err(base) => Err(Error { base, location: args.location }),
		}
	}

	fn elided() -> Result<Self, BaseError> {
		// self.location = Some(Self::information());
		Err(BaseError::MissingValue)
	}

	fn append(&mut self, _args: &mut Arguments) -> Result<(), BaseError> {
		Err(BaseError::Duplicate)
	}
}

/// An item that can be partially constructed
pub trait Formable {
	type Partial: Partial;

	// fn will_eat(name: &str) -> bool {
	// 	<Self::Partial as Partial>::will_eat(name)
	// }
}

/// A partial construction for a `Formable`
///
/// ```rust
/// use lahl::{Formable, Partial, Arguments};
///
/// #[derive(Default)]
/// struct X { a: usize, b: usize, c: usize }
///
/// impl Formable for X { type Partial = X; }
/// impl Partial for X {
/// 	type Out = X;
///
/// 	fn new() -> Self { Self::default() }
///
/// 	fn set_use_arguments_key(&mut self, args: &mut Arguments) -> Result<(), lahl::PartialSetError> {
/// 		match args.key() {
/// 			Some("a") => { self.a = todo!(); Ok(()) },
/// 			_ => todo!(),
/// 		}
/// 	}
///
/// 	fn finish(self) -> Result<Self::Out, lahl::BaseError> {
/// 		Ok(self)
/// 	}
/// }
///
/// let x = <X as Formable>::Partial::new();
/// // x.set("a", &mut Arguments::from_vec(vec!["21"]));
/// let x = x.finish().unwrap();
/// // assert_eq!(x.a, 21);
/// ```
pub trait Partial {
	type Out;

	fn new() -> Self;

	/// used by positional, may be removed in future
	fn set(&mut self, key: &str, args: &mut Arguments) -> Result<(), PartialSetError> {
		// TODO bit awkward
		match args.front {
			Some(ref mut front) => {
				*front = format!("{key}={front}");
			}
			None => {
				args.front = Some(key.to_owned());
			}
		};
		self.set_use_arguments_key(args)
	}

	fn set_use_arguments_key(&mut self, args: &mut Arguments) -> Result<(), PartialSetError>;

	fn finish(self) -> Result<Self::Out, BaseError>;
}

/// TODO injest PartialFinishError
#[derive(Debug, PartialEq)]
pub enum BaseError {
	MissingValue,
	ParseError,
	Duplicate,
	Missing(String),
	Excess(String),
	Help,
	/// From `enum` (or inner)
	Unknown(String),
}

#[derive(Debug, PartialEq)]
pub enum PartialSetError {
	Inner(BaseError),
	Unknown,
}

impl From<BaseError> for PartialSetError {
	fn from(base: BaseError) -> Self {
		Self::Inner(base)
	}
}

#[derive(Debug, PartialEq)]
pub enum PartialFinishError {
	/// TODO as array
	Missing(String),
}

#[derive(Debug, PartialEq)]
pub struct Error {
	pub base: BaseError,
	pub location: Option<Parameter<'static>>,
}

impl FromArgs for String {
	fn information() -> Parameter<'static> {
		Parameter::Leaf {
			optional: false,
			name: Some(NameDescription { name: "string", description: "argument verbatim" }),
		}
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		args.next_arg::<Self>()
	}
}

impl FromArgs for std::path::PathBuf {
	fn information() -> Parameter<'static> {
		Parameter::Leaf {
			optional: false,
			name: Some(NameDescription { name: "path", description: "a path" }),
		}
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		args.next_arg::<Self>().map(|arg| std::path::PathBuf::from(arg))
	}
}

impl FromArgs for usize {
	fn information() -> Parameter<'static> {
		Parameter::Leaf {
			optional: false,
			name: Some(NameDescription { name: "usize", description: "unsigned integer" }),
		}
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		args.next_arg::<Self>().and_then(|arg| arg.parse().map_err(|_| BaseError::ParseError))
	}
}

impl<T: FromArgs, U: FromArgs> FromArgs for (T, U) {
	fn information() -> Parameter<'static> {
		Parameter::Group {
			name: None, // Some(NameDescription { name: "pair", description: "" }),
			unnamed: vec![T::information(), U::information()],
			named: Vec::new(),
		}
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		let t = T::from_args_instep(args)?;
		let u = U::from_args_instep(args)?;
		Ok((t, u))
	}
}

impl FromArgs for bool {
	fn elided() -> Result<Self, BaseError> {
		Ok(false)
	}

	fn information() -> Parameter<'static> {
		Parameter::Leaf {
			optional: false,
			name: Some(NameDescription { name: "boolean", description: "flag" }),
		}
	}

	fn from_args_instep(_args: &mut Arguments) -> Result<Self, BaseError> {
		Ok(true)
	}
}

impl FromArgs for () {
	fn elided() -> Result<Self, BaseError> {
		Ok(())
	}

	fn information() -> Parameter<'static> {
		Parameter::Unit
	}

	fn from_args_instep(_args: &mut Arguments) -> Result<Self, BaseError> {
		Ok(())
	}
}

impl<T: FromArgs> FromArgs for Option<T> {
	fn information() -> Parameter<'static> {
		Parameter::Leaf { optional: true, name: T::information().get_name() }
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		let inner = T::from_args_instep(args);
		match inner {
			Ok(value) => Ok(Some(value)),
			Err(BaseError::MissingValue) => Ok(None),
			Err(err) => Err(err),
		}
	}

	fn elided() -> Result<Self, BaseError> {
		Ok(None)
	}

	// TODO
	fn append(&mut self, args: &mut Arguments) -> Result<(), BaseError> {
		if let Some(this) = self {
			this.append(args)
		} else {
			*self = Some(T::from_args_instep(args)?);
			Ok(())
		}
	}
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Parseable<T: std::str::FromStr>(pub T);

impl<T: std::str::FromStr> FromArgs for Parseable<T> {
	fn information() -> Parameter<'static> {
		Parameter::Leaf { optional: false, name: None }
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		args.next_arg::<Self>().and_then(|arg| match arg.parse() {
			Ok(v) => Ok(Self(v)),
			Err(_) => Err(BaseError::ParseError),
		})
	}
}

impl<T: std::str::FromStr> Parseable<T> {
	pub fn value(self) -> T {
		self.0
	}
}

impl<T: FromArgs> FromArgs for Vec<T> {
	fn information() -> Parameter<'static> {
		// TODO
		Parameter::Leaf { optional: false, name: None }
	}

	fn from_args_instep(args: &mut Arguments) -> Result<Self, BaseError> {
		let mut members: Vec<T> = Vec::new();
		parse_keep_going_on_comma(args, &mut members)?;
		Ok(members)
	}

	fn elided() -> Result<Self, BaseError> {
		Ok(Vec::new())
	}

	fn append(&mut self, args: &mut Arguments) -> Result<(), BaseError> {
		parse_keep_going_on_comma(args, self)
	}
}

fn parse_keep_going_on_comma<T: FromArgs>(
	args: &mut Arguments,
	col: &mut Vec<T>,
) -> Result<(), BaseError> {
	let value = T::from_args_instep(args)?;
	col.push(value);
	while args.next_is(",") {
		let _arg = args.next_arg::<T>().unwrap();
		let value = T::from_args_instep(args)?;
		col.push(value);
	}
	Ok(())
}

impl Error {
	pub fn print_with_exit_code(self) -> std::process::ExitCode {
		self.print();
		std::process::ExitCode::FAILURE
	}

	pub fn print(self) {
		match self.base {
			BaseError::MissingValue => {
				eprintln!("missing value");
			}
			BaseError::ParseError => {
				eprintln!("parse error");
			}
			BaseError::Duplicate => {
				eprintln!("parse error");
			}
			BaseError::Missing(missing) => {
				eprintln!("missing {missing:?}");
			}
			BaseError::Excess(excess) => {
				eprintln!("unexpected {excess:?} (did not get passed)");
			}
			BaseError::Help => {
				assert!(self.location.is_some(), "--help but no location");
			}
			// From `enum` etc
			BaseError::Unknown(arg) => {
				eprintln!("unknown {arg:?}");
				assert!(self.location.is_some(), "--help but no location");
			}
		}
		if let Some(location) = self.location {
			help::print_information(location);
		}
	}
}
