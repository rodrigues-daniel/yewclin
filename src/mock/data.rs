use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Patient {
    pub id: String,
    pub name: String,
    pub age: u8,
    pub diagnosis: String,
    pub engagement_score: f32,
    pub attendance_rate: f32,
    pub risk_level: RiskLevel,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

impl RiskLevel {
    pub fn color(&self) -> &'static str {
        match self {
            Self::Low => "green",
            Self::Medium => "yellow",
            Self::High => "red",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Low => "Low Risk",
            Self::Medium => "Medium Risk",
            Self::High => "High Risk",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Appointment {
    pub id: String,
    pub patient_name: String,
    pub date: String,
    pub time: String,
    pub therapist: String,
    pub status: AppointmentStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AppointmentStatus {
    Scheduled,
    Confirmed,
    Completed,
    NoShow,
}

impl AppointmentStatus {
    pub fn color(&self) -> &'static str {
        match self {
            Self::Scheduled => "blue",
            Self::Confirmed => "green",
            Self::Completed => "gray",
            Self::NoShow => "red",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Scheduled => "Scheduled",
            Self::Confirmed => "Confirmed",
            Self::Completed => "Completed",
            Self::NoShow => "No Show",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskStatus {
    Assigned,
    InProgress,
    Completed,
}

impl TaskStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Assigned => "Assigned",
            Self::InProgress => "In Progress",
            Self::Completed => "Completed",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClinicMetrics {
    pub no_show_rate: f32,
    pub confirmation_rate: f32,
    pub engagement_rate: f32,
    pub total_patients: u32,
    pub active_patients: u32,
}

pub fn get_mock_patients() -> Vec<Patient> {
    vec![
        Patient {
            id: "p1".to_string(),
            name: "Lucas Silva".to_string(),
            age: 5,
            diagnosis: "Autism Spectrum Disorder".to_string(),
            engagement_score: 85.5,
            attendance_rate: 95.0,
            risk_level: RiskLevel::Low,
        },
        Patient {
            id: "p2".to_string(),
            name: "João Santos".to_string(),
            age: 6,
            diagnosis: "Speech Delay".to_string(),
            engagement_score: 72.0,
            attendance_rate: 80.0,
            risk_level: RiskLevel::Medium,
        },
        Patient {
            id: "p3".to_string(),
            name: "Maria Oliveira".to_string(),
            age: 4,
            diagnosis: "Autism Spectrum Disorder".to_string(),
            engagement_score: 55.0,
            attendance_rate: 65.0,
            risk_level: RiskLevel::High,
        },
        Patient {
            id: "p4".to_string(),
            name: "Pedro Costa".to_string(),
            age: 7,
            diagnosis: "Apraxia".to_string(),
            engagement_score: 91.0,
            attendance_rate: 100.0,
            risk_level: RiskLevel::Low,
        },
    ]
}

pub fn get_mock_appointments() -> Vec<Appointment> {
    vec![
        Appointment {
            id: "a1".to_string(),
            patient_name: "Lucas Silva".to_string(),
            date: "2026-02-26".to_string(),
            time: "09:00 AM".to_string(),
            therapist: "Dr. Ana Paula".to_string(),
            status: AppointmentStatus::Confirmed,
        },
        Appointment {
            id: "a2".to_string(),
            patient_name: "João Santos".to_string(),
            date: "2026-02-26".to_string(),
            time: "10:30 AM".to_string(),
            therapist: "Dr. Bruno".to_string(),
            status: AppointmentStatus::Scheduled,
        },
        Appointment {
            id: "a3".to_string(),
            patient_name: "Maria Oliveira".to_string(),
            date: "2026-02-27".to_string(),
            time: "02:00 PM".to_string(),
            therapist: "Dr. Ana Paula".to_string(),
            status: AppointmentStatus::Scheduled,
        },
        Appointment {
            id: "a4".to_string(),
            patient_name: "Pedro Costa".to_string(),
            date: "2026-02-27".to_string(),
            time: "03:30 PM".to_string(),
            therapist: "Dr. Carlos".to_string(),
            status: AppointmentStatus::Confirmed,
        },
    ]
}

pub fn get_mock_tasks() -> Vec<Task> {
    vec![
        Task {
            id: "t1".to_string(),
            title: "Daily Pronunciation Practice".to_string(),
            description: "Practice 5 new words with parent".to_string(),
            status: TaskStatus::InProgress,
        },
        Task {
            id: "t2".to_string(),
            title: "Video Recording".to_string(),
            description: "Record a short video of reading practice".to_string(),
            status: TaskStatus::Assigned,
        },
        Task {
            id: "t3".to_string(),
            title: "Listening Exercise".to_string(),
            description: "Complete the phoneme listening game".to_string(),
            status: TaskStatus::Completed,
        },
    ]
}

pub fn get_mock_metrics() -> ClinicMetrics {
    ClinicMetrics {
        no_show_rate: 8.5,
        confirmation_rate: 94.2,
        engagement_rate: 87.3,
        total_patients: 24,
        active_patients: 18,
    }
}

pub fn get_chart_data() -> Vec<(String, f32)> {
    vec![
        ("Mon".to_string(), 82.0),
        ("Tue".to_string(), 85.5),
        ("Wed".to_string(), 78.0),
        ("Thu".to_string(), 91.0),
        ("Fri".to_string(), 87.3),
        ("Sat".to_string(), 73.0),
        ("Sun".to_string(), 80.5),
    ]
}
