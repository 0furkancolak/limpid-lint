use super::*;

#[test]
fn a_file_name_cannot_smuggle_in_a_workflow_command() {
    let error = FileError { path: PathBuf::from("a\n::error::b"), message: "50%\r\n::stop".to_owned() };
    let report = Report { errors: vec![error], ..Report::default() };
    let mut output = Vec::new();

    report.write(&mut output, Format::Github).unwrap();

    let text = String::from_utf8(output).unwrap();
    assert_eq!(text, "::error file=a%0A%3A%3Aerror%3A%3Ab,title=limpid-lint::50%25%0D%0A::stop\n");
}
