use async_nats::Subscriber;

pub struct InboxSubscription {
    pub subscriber: Subscriber,
    pub inbox: String,
}
