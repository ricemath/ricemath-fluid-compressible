% Made by r/tools/generate.py. Do not edit.
\name{mach_angle}
\alias{mach_angle}
\alias{mach_angle_f32}
\title{mach angle}
\description{Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.}
\usage{
mach_angle(mach)
mach_angle_f32(mach)
}
\arguments{
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
}
\value{The Mach angle (radian). It is pi / 2 at Mach 1.}
