use authn::authn_service_server::{AuthnService, AuthnServiceServer};
use authn::*;

use tonic::{Request, Response, Status, transport::Server};

pub mod authn {
    tonic::include_proto!("authn");
}

#[derive(Default)]
struct AuthnSvc;

#[tonic::async_trait]
impl AuthnService for AuthnSvc {
    async fn signup(
        &self,
        req: Request<SignupRequest>,
    ) -> Result<Response<SignupResponse>, Status> {
        let r = req.into_inner();
        if r.email.is_empty() || r.password.is_empty() {
            return Err(Status::invalid_argument("email and password required"));
        }
        // TODO: hash password, store user, issue tokens
        Err(Status::unimplemented("signup"))
    }

    async fn login(&self, req: Request<LoginRequest>) -> Result<Response<LoginResponse>, Status> {
        let _r = req.into_inner();
        // TODO: verify password, issue tokens
        Err(Status::unimplemented("login"))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "0.0.0.0:50051".parse()?;

    Server::builder()
        .add_service(AuthnServiceServer::new(AuthnSvc::default()))
        .serve(addr)
        .await?;

    Ok(())
}
