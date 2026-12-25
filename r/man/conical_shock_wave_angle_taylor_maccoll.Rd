% Made by r/tools/generate.py. Do not edit.
\name{conical_shock_wave_angle_taylor_maccoll}
\alias{conical_shock_wave_angle_taylor_maccoll}
\alias{conical_shock_wave_angle_taylor_maccoll_f32}
\title{conical shock wave angle taylor maccoll}
\description{Tells you the shock angle around a sharp cone when you know the cone half angle.}
\usage{
conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch)
conical_shock_wave_angle_taylor_maccoll_f32(gamma, mach, theta, branch)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{mach}{the Mach number}
\item{theta}{the cone angle in radians}
\item{branch}{the shock branch: "weak" or "strong"}
}
\value{A number.}
