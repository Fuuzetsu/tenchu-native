use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn transformView(&self, axes: i32) {
        let mut eye: i32 = 0;
        let mut lookAt: i32 = 0;
        self.loadTransform(axes);
        eye = self.i32(data::mapView) + field::ActorView_eye;
        self.transformVector(self.i32(data::mapView) + field::ActorView_renderEye, eye);
        lookAt = self.i32(data::mapView) + field::ActorView_lookAt;
        self.transformVector(
            self.i32(data::mapView) + field::ActorView_renderFocus,
            lookAt,
        );
        self.buildViewMatrices(self.i32(data::mapView));
        self.getViewRotation(
            self.i32(data::mapView) + field::ActorView_viewRotation,
            data::viewMatrix,
        );
    }
    pub(crate) fn initViews(&self) {
        let locals = self.locals(64);
        let mut i: i32 = 0;
        let mut out: i32 = 0;
        let axes = locals.at(0);
        self.put_f32(data::viewAspect, 480.0f32 / 272.0f32);
        self.put_f32(data::viewScale, 1.0f32);
        self.put_f32(data::viewDistance, 450.0f32);
        self.put_f32(data::viewMinDepth, 0.0f32);
        self.put_f32(data::viewMaxDepth, 230000000.0f32);
        self.put_f32(data::viewNear, 86.0f32);
        self.put_f32(data::viewFar, 4000.0f32);
        self.put_f32(
            data::fieldOfView,
            self.viewFov(self.f32(data::viewDistance)),
        );
        i = 0;
        'cycle1: while i < 8 {
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_distance,
                450.0f32,
            );
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_reserved6C,
                -1.0f32,
            );
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_reserved64,
                0.0f32,
            );
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_reserved7C,
                -1.0f32,
            );
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_reserved74,
                0.0f32,
            );
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_reserved70,
                0.0f32,
            );
            self.put_f32(
                (data::actorViews + i * 496) + field::ActorView_shakeAngle,
                0.0f32,
            );
            out = (data::actorViews + i * 496) + field::ActorView_eye;
            self.storeVector(out, data::defaultEye);
            out = (data::actorViews + i * 496) + field::ActorView_lookAt;
            self.storeVector(out, data::defaultFocus);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mapView, data::actorViews);
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        self.transformView(axes);
    }
    pub(crate) fn distanceForFov(&self, degrees: f32) -> f32 {
        136.0f32
            * ((1.5707963705062866f32 - (0.5f32 * (0.01745329238474369f32 * degrees))) as f32).tan()
    }
    pub(crate) fn viewFov(&self, distance: f32) -> f32 {
        let angle: f32 = ((distance / 136.0f32) as f32).atan();
        3.1415927410125732f32 - (2.0f32 * angle)
    }
    pub(crate) fn buildViewMatrices(&self, view: i32) {
        let locals = self.locals(48);
        let eye = locals.at(0);
        let focus = locals.at(16);
        let up = locals.at(32);
        self.gumInitStacks(data::viewStack, 1, 1, 0, 0);
        self.gumMatrixMode(1);
        self.gumLoadIdentity();
        self.put_f32(
            eye + field::ViewPoint_x,
            self.f32((view + field::ActorView_renderEye) + field::Vec4_x),
        );
        self.put_f32(
            eye + field::ViewPoint_y,
            self.f32((view + field::ActorView_renderEye) + field::Vec4_y),
        );
        self.put_f32(
            eye + field::ViewPoint_z,
            self.f32((view + field::ActorView_renderEye) + field::Vec4_z),
        );
        self.put_f32(
            focus + field::ViewPoint_x,
            self.f32((view + field::ActorView_renderFocus) + field::Vec4_x),
        );
        self.put_f32(
            focus + field::ViewPoint_y,
            self.f32((view + field::ActorView_renderFocus) + field::Vec4_y),
        );
        self.put_f32(
            focus + field::ViewPoint_z,
            self.f32((view + field::ActorView_renderFocus) + field::Vec4_z),
        );
        self.put_f32(up + field::ViewPoint_x, 0.0f32);
        self.put_f32(up + field::ViewPoint_y, 1.0f32);
        self.put_f32(up + field::ViewPoint_z, 0.0f32);
        self.gumLookAt(eye, focus, up);
        self.gumStoreMatrix(data::viewMatrix);
        self.put_f32(
            data::fieldOfView,
            self.viewFov(self.f32(view + field::ActorView_distance)),
        );
        self.gumMatrixMode(0);
        self.gumLoadIdentity();
        self.gumPerspective(
            self.f32(data::fieldOfView),
            480.0f32 / 272.0f32,
            self.f32(data::viewNear),
            self.f32(data::viewFar),
        );
        self.gumStoreMatrix(data::projectionMatrix);
        self.subtractVector(
            view + field::ActorView_eyeFromFocus,
            view + field::ActorView_eye,
            view + field::ActorView_lookAt,
        );
        self.put_f32(
            data::viewDistance,
            self.f32(view + field::ActorView_distance),
        );
        self.memcpy(data::viewEye, view + field::ActorView_eye, 16);
        self.memcpy(data::viewFocus, view + field::ActorView_lookAt, 16);
        self.memcpy(
            data::viewDirectionVector,
            view + field::ActorView_eyeFromFocus,
            16,
        );
        self.memcpy(data::sceneWork, view + field::ActorView_reserved40, 16);
    }
    pub(crate) fn applyView(&self) {
        let locals = self.locals(64);
        let axes = locals.at(0);
        self.memset(axes, 0, 64);
        self.put_f32(axes + 0, 1.0f32);
        self.put_f32(axes + 4, 0.0f32);
        self.put_f32(axes + 8, 0.0f32);
        self.put_f32(axes + 12, 0.0f32);
        self.put_f32(axes + 16, 0.0f32);
        self.put_f32(axes + 20, -1.0f32);
        self.put_f32(axes + 24, 0.0f32);
        self.put_f32(axes + 28, 0.0f32);
        self.put_f32(axes + 32, 0.0f32);
        self.put_f32(axes + 36, 0.0f32);
        self.put_f32(axes + 40, -1.0f32);
        self.put_f32(axes + 44, 0.0f32);
        self.put_f32(axes + 48, 0.0f32);
        self.put_f32(axes + 52, 0.0f32);
        self.put_f32(axes + 56, 0.0f32);
        self.put_f32(axes + 60, 1.0f32);
        self.transformView(axes);
        self.sceGuSetMatrix(1, data::viewMatrix);
        self.geViewMatrix(data::viewMatrix);
        self.sceGuSetMatrix(0, data::projectionMatrix);
        self.geProjectionMatrix(data::projectionMatrix);
    }
}
