use xdp_cargo::{XdpContext, XdpAction};

#[xdp]
pub fn aegis_xdp_injector(ctx: XdpContext) -> XdpAction {
    let packet = ctx.get_packet();
    let threat_score: f32 = map_lookup_threat_score(packet.signature());

    match threat_score {
        s if s > 0.85 => {
            redirect_to_void(ctx, packet);
            XdpAction::REDIRECT
        },
        s if s > 0.50 => {
            mark_for_mirage_shadowing(packet);
            XdpAction::PASS
        },
        _ => XdpAction::PASS,
    }
}
