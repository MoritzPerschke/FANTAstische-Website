use leptos::server_fn::ServerFnError;

// This looks hilarious
/// Meant as a placeholder during development, as to not forget it in places where it's needed
/// **RETURNS TRUE NO MATTER WHAT**
pub async fn is_admin() -> Result<bool, ServerFnError> {
    Ok(true)
}

// using ServerFnError to later do this:
// if session_valid() {
//   Ok(())
// } else {
//   Err(ServerFnError("not authorized"))
// }
pub async fn require_admin() -> Result<(), ServerFnError> {
    Ok(())
}
