//! 展开、收起按屏幕刷新率运行；其他动效沿用应用的低频策略。
use std::time::{Duration,Instant};

#[link(name="winmm")]
extern "system" {
    fn timeBeginPeriod(period:u32)->u32;
    fn timeEndPeriod(period:u32)->u32;
}

fn refresh_interval(hz:u32)->Duration {
    Duration::from_secs_f64(1.0/if (24..=1000).contains(&hz){hz as f64}else{60.0})
}

pub struct FramePacer {
    at:Instant,
    refresh:Duration,
    resizing:bool,
    high_resolution:bool,
    after_capture:bool,
}

impl FramePacer {
    pub fn new()->Self {
        Self{at:Instant::now(),refresh:refresh_interval(0),resizing:false,high_resolution:false,after_capture:false}
    }

    pub fn set_refresh_rate(&mut self,hz:u32){self.refresh=refresh_interval(hz);}

    pub fn begin(&mut self,prestarted:Option<Instant>){
        // 兼容渲染已在取输入前等待并读回截图，沿用起点，不能在这里再次限帧。
        if let Some(start)=prestarted {self.at=start;self.after_capture=true;return;}
        // 沿用 0.6.72 的交付帧策略：截图回调后的这一帧不再额外睡一次。
        if std::mem::replace(&mut self.after_capture,false) {self.at=Instant::now();return;}
        // 输入和 egui 控件可请求立即重绘，仍需限速；不用驱动 vsync，避开 Intel 忙等待。
        let interval=if self.resizing{self.refresh}else{refresh_interval(60)};
        let delay=interval.saturating_sub(self.at.elapsed());
        if !delay.is_zero(){std::thread::sleep(delay);}
        self.at=Instant::now();
    }

    pub fn set_resizing(&mut self,resizing:bool){
        self.resizing=resizing;
        // 高精度定时仅覆盖短暂形变，结束或退出时归还，避免常驻耗电。
        if resizing && !self.high_resolution {
            self.high_resolution=unsafe{timeBeginPeriod(1)==0};
        } else if !resizing && self.high_resolution {
            unsafe{timeEndPeriod(1);}
            self.high_resolution=false;
        }
    }

    pub fn deadline(&self,background:Duration)->Instant {
        self.at+if self.resizing {self.refresh}else{background}
    }

    pub fn repaint_after(&self,background:Duration)->Duration {
        if self.resizing {self.deadline(background).saturating_duration_since(Instant::now())} else {background}
    }
}

impl Drop for FramePacer {
    fn drop(&mut self){self.set_resizing(false);}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compatible_capture_reuses_frame_start_and_the_same_resize_deadline(){
        let mut pacer=FramePacer::new();pacer.set_refresh_rate(144);pacer.resizing=true;
        let start=Instant::now()-Duration::from_millis(2);
        pacer.begin(Some(start));
        assert_eq!(pacer.at,start,"截图已限帧，应用不能重新等待或重置起点");
        assert_eq!(pacer.deadline(Duration::from_secs_f64(1.0/60.0)),start+refresh_interval(144));
        pacer.resizing=false;
        let page_interval=Duration::from_secs_f64(1.0/60.0);
        assert_eq!(pacer.deadline(page_interval),start+page_interval,"仅翻页时保留新版 60 帧调度");
        assert_eq!(pacer.repaint_after(Duration::from_secs(1)),Duration::from_secs(1));
        assert!(pacer.after_capture);
        let delivery_start=Instant::now();
        pacer.begin(None);
        assert!(!pacer.after_capture,"截图交付帧只能免等待一次");
        assert!(pacer.at>=delivery_start,"交付帧更新起点，避免沿用旧截图的过期时间");
    }

    #[test]
    fn resize_uses_monitor_rate_and_subtracts_frame_work(){
        let mut pacer=FramePacer::new();
        for hz in [60,75,120,144,165,240,360] {
            pacer.set_refresh_rate(hz);
            pacer.resizing=true;
            pacer.at=Instant::now()-Duration::from_millis(2);
            let before=pacer.at.elapsed();
            let delay=pacer.repaint_after(Duration::from_secs(1));
            let after=pacer.at.elapsed();
            assert!(delay<=refresh_interval(hz).saturating_sub(before));
            assert!(delay>=refresh_interval(hz).saturating_sub(after));
        }
        pacer.at=Instant::now()-Duration::from_secs(1);
        assert_eq!(pacer.repaint_after(Duration::from_secs(1)),Duration::ZERO,"慢帧立即补画，不再额外等一帧");
    }

    #[test]
    fn settled_content_keeps_low_rates_and_unknown_monitors_fall_back(){
        let mut pacer=FramePacer::new();pacer.set_refresh_rate(240);
        for ms in [17,33,50,100,1000] {
            let delay=Duration::from_millis(ms);
            assert_eq!(pacer.repaint_after(delay),delay);
        }
        for hz in [0,1,1001,u32::MAX]{assert_eq!(refresh_interval(hz),refresh_interval(60));}
    }
}
