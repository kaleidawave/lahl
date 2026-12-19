fn main() {
	use lahl::FromArgs;

	#[derive(FromArgs, PartialEq, Debug)]
	struct WithGroup {
		owned: String,
		// #[lahl(group)]
		inner: Inner
	}

	#[derive(FromArgs, PartialEq, Debug)]
	struct Inner {
		value: Option<String>,
		flag: bool
	}

	let result = WithGroup::from_vec(vec!["--owned=hi"]);
	assert_eq!(
		result,
		Ok(WithGroup {
			owned: "hi".to_owned(),
			inner: Inner { value: None, flag: false }
		})
	);

	let result = WithGroup::from_vec(vec!["--value", "40", "--owned=hi"]);
	assert_eq!(
		result,
		Ok(WithGroup {
			owned: "hi".to_owned(),
			inner: Inner { value: Some("40".to_owned()), flag: false }
		})
	);

	let result = WithGroup::from_vec(vec!["--owned=hi", "--flag"]);
	assert_eq!(
		result,
		Ok(WithGroup {
			owned: "hi".to_owned(),
			inner: Inner { value: None, flag: true }
		})
	);
}
